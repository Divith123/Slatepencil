import { drizzleAdapter } from "@better-auth/drizzle-adapter";
import { expo } from "@better-auth/expo";
import { passkey } from "@better-auth/passkey";
import { sso } from "@better-auth/sso";
import { betterAuth } from "better-auth";
import { APIError, createAuthMiddleware, getSessionFromCtx, isAPIError } from "better-auth/api";
import { emailOTP, openAPI, twoFactor } from "better-auth/plugins";
import type { Sql } from "postgres";
import type { buildSecondaryStorage } from "./cache/secondary-storage.js";
import type { AuthConfig } from "./config.js";
import type { Database } from "./database/client.js";
import * as schema from "./database/schema.js";
import passwordPolicy from "../../crates/domain-core/src/password-policy.json" with { type: "json" };
import { refuseEmailChangeForParent, refuseWhileFounder } from "./guards/account-guards.js";
import { isOwnPicture, publicUrlOf } from "./guards/pictures.js";
import { whyNotUpdate, type UpdateBody } from "./guards/update-guard.js";
import { describeError, type Logger } from "./log.js";
import type { Mailer } from "./mail/types.js";
import { otpEmail, resetPasswordEmail } from "./mail/templates/templates.js";

const BRAND_NAME = "Slatepencil";

const OTP_MINUTES = 5;
const RESET_TOKEN_SECONDS = 60 * 60;

/**
 * better-auth builds its links on the API origin. The user clicks in a mail client, so the landing
 * page has to be the web app instead.
 */
function toWebLink(webUrl: string, rawUrl: string, path: string): string {
  const url = URL.parse(rawUrl);
  if (!url) return rawUrl;
  url.searchParams.set("callbackURL", `${webUrl}${path}`);
  return url.toString();
}

/** What the sign-in library is built from. `sql` and `db` are the same pool. */
export interface AuthDependencies {
  db: Database;
  sql: Sql;
  mailer: Mailer;
  logger: Logger;
  settings: Pick<AuthConfig, "web" | "betterAuth" | "oauth" | "sso" | "isProd" | "s3">;
  secondaryStorage: ReturnType<typeof buildSecondaryStorage> | undefined;
}

/**
 * The sign-in library with the options the earlier API gave it: the same plugins, the
 * same rate limits, the same cookie settings. The session cookie (`better-auth.session_token`,
 * `__Secure-` prefixed when `isProd`) is signed with `betterAuth.secret`, the value the Rust API
 * verifies it with, so nothing here may change how a session is stored or signed.
 */
export function createAuth({
  db,
  sql,
  mailer,
  logger,
  settings,
  secondaryStorage,
}: AuthDependencies) {
  const { web, betterAuth: authSettings, oauth, sso: ssoSettings, isProd, s3 } = settings;
  const socialProviders: Record<string, { clientId: string; clientSecret: string }> = {};
  if (oauth.google) socialProviders.google = { ...oauth.google };
  if (oauth.apple) socialProviders.apple = { ...oauth.apple };
  if (oauth.microsoft) socialProviders.microsoft = { ...oauth.microsoft };

  async function deliverOtp(
    email: string,
    otp: string,
    purpose: "sign-in" | "two-step verification" | "email verification" | "email change",
  ): Promise<void> {
    const message = otpEmail({
      code: otp,
      expiresInMinutes: OTP_MINUTES,
      purpose,
      homeUrl: web.url,
    });
    await mailer.send({ to: email, ...message });
  }

  return betterAuth({
    appName: BRAND_NAME,
    baseURL: authSettings.baseURL,
    secret: authSettings.secret,
    telemetry: { enabled: false },

    // The library's own output goes through the same logger as everything else: errors by name and
    // message, never the objects it was holding (a session, a token, a request). `logger.level` is
    // left unset on purpose: any level below "info" makes the library print the message of every
    // refusal it answers with, in its own format, around this logger.
    logger: {
      disableColors: true,
      log: (level, message, ...args) => {
        const detail = args
          .filter((arg): arg is Error => arg instanceof Error)
          .map(describeError)
          .join("; ");
        const fields = detail ? { detail } : {};
        if (level === "error") logger.error(`better-auth: ${message}`, fields);
        else logger.warn(`better-auth: ${message}`, fields);
      },
    },

    // A refusal the caller was told about (wrong password, a rule in a guard) is not an incident.
    // What is left is a failure of ours, and is logged by name and message only.
    onAPIError: {
      onError: (error) => {
        if (isAPIError(error) && error.statusCode < 500) return;
        logger.error("better-auth: a request failed", { error: describeError(error) });
      },
    },

    trustedOrigins: async (request) => {
      // The mobile app signs in from its own URL scheme.
      const base = [...authSettings.trustedOrigins, "slatepencil://"];
      if (!request) return base;
      const { pathname } = new URL(request.url);
      // OIDC discovery fetches IdP metadata, so those origins have to be allowed
      // for the register call only.
      if (pathname.endsWith("/sso/register")) return [...base, ...ssoSettings.trustedOrigins];
      return base;
    },

    database: drizzleAdapter(db, {
      provider: "pg",
      schema,
    }),

    emailAndPassword: {
      enabled: true,
      requireEmailVerification: true,
      autoSignIn: true,
      minPasswordLength: passwordPolicy.minLength,
      maxPasswordLength: passwordPolicy.maxLength,
      resetPasswordTokenExpiresIn: RESET_TOKEN_SECONDS,
      revokeSessionsOnPasswordReset: true,
      sendResetPassword: async ({ user, url }) => {
        await mailer.send({
          to: user.email,
          ...resetPasswordEmail({
            url: toWebLink(web.url, url, "/reset-password"),
            name: user.name,
            homeUrl: web.url,
          }),
        });
      },
      onPasswordReset: async ({ user }) => {
        logger.info("password reset", { userId: user.id });
      },
    },

    emailVerification: {
      // No sendVerificationEmail here on purpose: better-auth merges plugin
      // init options with defu (root wins), so a root sender would shadow the
      // emailOTP plugin's overrideDefaultEmailVerification and mail a link
      // instead of the code the verify screen expects.
      sendOnSignUp: true,
      sendOnSignIn: true,
      autoSignInAfterVerification: true,
      afterEmailVerification: async (user) => {
        logger.info("email verified", { userId: user.id });
      },
    },

    socialProviders,

    user: {
      // The theme is the one thing of the profile kept beside the account's own fields. It is set
      // through the library's own update route, which the `before` hook below checks.
      additionalFields: {
        theme: { type: "string", required: false, defaultValue: "system" },
      },
      deleteUser: {
        enabled: true,
        // Closing a founder's account would close their institution with it (the founder owns it, and
        // everything in it goes with it), so the account cannot be deleted until they hand it over or
        // delete the institution on purpose.
        beforeDelete: async (user) => {
          await refuseWhileFounder(sql, user.id);
        },
      },
    },

    account: {
      accountLinking: {
        enabled: true,
        trustedProviders: (["google", "apple", "microsoft"] as const).filter((provider) =>
          Boolean(socialProviders[provider]),
        ),
      },
    },

    session: {
      expiresIn: 60 * 60 * 24 * 7,
      updateAge: 60 * 60 * 24,
      // Postgres keeps the session row as well, so Redis is the fast path rather
      // than the only copy: a miss or an outage still signs the user in from the
      // database instead of dropping the session. The Rust API reads this row.
      storeSessionInDatabase: true,
      cookieCache: {
        enabled: true,
        maxAge: 60,
      },
    },

    secondaryStorage,

    // Sign-up codes and reset links are kept in Postgres as well as Redis. A code written while
    // Redis was not answering would otherwise be lost, and the person could never finish signing up.
    // Their identifiers (the reset token, the email an OTP was sent to) are stored hashed, so a read
    // of the table or the cache yields nothing usable; a lookup still finds a row written in plain
    // before this was turned on, so no outstanding link stops working.
    verification: { storeInDatabase: true, storeIdentifier: "hashed" },

    // A password is reset by the emailed link (`/request-password-reset`). The email-otp plugin's own
    // reset-by-code routes are a second way in that the product never offers, so they are closed.
    disabledPaths: [
      "/email-otp/request-password-reset",
      "/email-otp/reset-password",
      "/forget-password/email-otp",
    ],

    rateLimit: {
      enabled: true,
      // Counters live in Redis when it is configured (one atomic increment, no
      // round trip to Postgres on every auth call); without Redis this stays on
      // the database exactly as before.
      storage: secondaryStorage ? "secondary-storage" : "database",
      window: 60,
      max: 60,
      customRules: {
        "/sign-in/email": { window: 60, max: 5 },
        "/sign-in/email-otp": { window: 60, max: 5 },
        "/sign-in/passkey": { window: 60, max: 10 },
        "/sign-in/social": { window: 60, max: 10 },
        "/request-password-reset": { window: 60 * 15, max: 5 },
        "/send-verification-email": { window: 60 * 15, max: 5 },
        "/email-otp/send-verification-otp": { window: 60 * 15, max: 5 },
        "/two-factor/*": { window: 60, max: 10 },
        "/sso/register": { window: 60 * 15, max: 5 },
        "/sign-up/email": { window: 60 * 15, max: 10 },
      },
    },

    advanced: {
      useSecureCookies: isProd,
      // The library skips its origin (CSRF) check on its own when NODE_ENV is "test" or TEST is set.
      // Said outright, so no environment can switch the check off by accident.
      disableOriginCheck: false,
      ipAddress: {
        // Only the header `http/client-ip.ts` rewrites from the socket address. x-real-ip is not
        // rewritten there, so a client could set it.
        ipAddressHeaders: ["x-forwarded-for"],
      },
    },

    hooks: {
      before: createAuthMiddleware(async (ctx) => {
        if (ctx.path === "/update-user") {
          const session = await getSessionFromCtx(ctx);
          if (!session) return;
          const body = (ctx.body ?? {}) as UpdateBody;
          const reason = whyNotUpdate(body, (url) =>
            isOwnPicture(url, session.user.id, (key) => publicUrlOf(s3, key)),
          );
          if (reason)
            throw new APIError("BAD_REQUEST", { message: reason, code: "INVALID_PROFILE_UPDATE" });
          return;
        }
        if (
          ctx.path === "/email-otp/request-email-change" ||
          ctx.path === "/email-otp/change-email"
        ) {
          const session = await getSessionFromCtx(ctx);
          if (session) await refuseEmailChangeForParent(sql, session.user.id);
          return;
        }
        if (ctx.path !== "/sso/register") return;

        const session = await getSessionFromCtx(ctx);
        const email = session?.user.email.toLowerCase();

        if (!session) {
          throw new APIError("UNAUTHORIZED", {
            message: "Sign in before registering an identity provider.",
            code: "SSO_SIGN_IN_REQUIRED",
          });
        }

        if (ssoSettings.adminEmails.length > 0 && !ssoSettings.adminEmails.includes(email ?? "")) {
          throw new APIError("FORBIDDEN", {
            message: "This account cannot register identity providers.",
            code: "SSO_REGISTRATION_FORBIDDEN",
          });
        }

        logger.info("SSO provider registered", { userId: session.user.id });
      }),
    },

    plugins: [
      // The mobile app keeps its session cookie in the OS key store and sends it to the Rust API.
      expo(),
      // Schema only: the reference page lives at /api/docs, merged with our own
      // endpoints, so better-auth's duplicate page stays off.
      openAPI({ disableDefaultReference: true }),
      passkey({
        rpID: web.hostname,
        rpName: BRAND_NAME,
        origin: web.url,
      }),
      twoFactor({
        issuer: BRAND_NAME,
        allowPasswordless: true,
        otpOptions: {
          period: OTP_MINUTES,
          digits: 6,
          allowedAttempts: 5,
          storeOTP: "hashed",
          sendOTP: async ({ user, otp }) => {
            await deliverOtp(user.email, otp, "two-step verification");
          },
        },
      }),
      sso(),
      emailOTP({
        changeEmail: { enabled: true },
        otpLength: 6,
        expiresIn: OTP_MINUTES * 60,
        allowedAttempts: 5,
        storeOTP: "hashed",
        // The verify screen is a code entry, not a link click.
        sendVerificationOnSignUp: true,
        overrideDefaultEmailVerification: true,
        sendVerificationOTP: async ({ email, otp, type }) => {
          // `/email-otp/send-verification-otp` also takes `type: "forget-password"`; with the reset
          // routes closed such a code could never be used, so none is mailed.
          if (type === "forget-password") return;
          const purpose =
            type === "sign-in"
              ? "sign-in"
              : type === "email-verification"
                ? "email verification"
                : type === "change-email"
                  ? "email change"
                  : "sign-in";
          await deliverOtp(email, otp, purpose);
        },
      }),
    ],
  });
}

export type Auth = ReturnType<typeof createAuth>;
