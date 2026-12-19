import { isIP } from "node:net";

export type Env = Readonly<Record<string, string | undefined>>;

/** What is wrong with the environment, in words that name the variable and never repeat its value. */
export class ConfigError extends Error {
  override name = "ConfigError";
}

type SocialProvider = "google" | "apple" | "microsoft";
type OAuthPair = { clientId: string; clientSecret: string };
type EmailDriver = "log" | "smtp" | "resend";

export interface AuthConfig {
  nodeEnv: string;
  isProd: boolean;
  port: number;
  host: string;
  databaseUrl: string;
  /** The PEM of the authority behind the database's certificate, when none of the pinned ones is. */
  databaseCaFile: string | undefined;
  databasePoolMax: number;
  trustedProxies: string[];
  betterAuth: { secret: string; baseURL: string; trustedOrigins: string[] };
  web: { url: string; hostname: string };
  oauth: Partial<Record<SocialProvider, OAuthPair>>;
  enabledSocialProviders: SocialProvider[];
  redis: { enabled: boolean; url: string };
  email: {
    driver: EmailDriver;
    from: string;
    resendApiKey: string | undefined;
    smtp: {
      host: string | undefined;
      port: number;
      secure: boolean;
      user: string | undefined;
      pass: string | undefined;
    };
  };
  sso: { adminEmails: string[]; trustedOrigins: string[] };
  s3: { endpoint: string; bucket: string };
}

const MIN_SECRET_LENGTH = 32;

/**
 * Reads and checks the environment once, when the process starts. A missing or malformed value
 * throws a {@link ConfigError} that names the variable, so a bad deployment stops at boot instead
 * of failing on somebody's first sign-in.
 *
 * The variable names are the ones the Rust API (`apps/api`) reads, so the same environment file works for both.
 * `BETTER_AUTH_SECRET` must be the value the Rust API is given: it signs the session cookie both
 * sides read.
 */
export function loadConfig(env: Env): AuthConfig {
  const read = (name: string, fallback?: string): string | undefined => {
    const value = env[name]?.trim();
    return value === undefined || value === "" ? fallback : value;
  };

  const required = (name: string, fallback?: string): string => {
    const value = read(name, fallback);
    if (value === undefined) {
      throw new ConfigError(
        `${name} is not set. Copy .env.example to .env at the repository root and fill it in.`,
      );
    }
    return value;
  };

  const csv = (name: string): string[] =>
    (read(name) ?? "")
      .split(",")
      .map((entry) => entry.trim().replace(/\/$/, ""))
      .filter(Boolean);

  const integer = (name: string, fallback: number): number => {
    const value = read(name);
    if (value === undefined) return fallback;
    if (!/^\d+$/.test(value)) throw new ConfigError(`${name} must be a whole number.`);
    return Number(value);
  };

  const url = (name: string, value: string, protocols: readonly string[]): URL => {
    const parsed = URL.parse(value);
    if (!parsed?.hostname || !protocols.includes(parsed.protocol)) {
      throw new ConfigError(
        `${name} is not a usable address (expected ${protocols.join(" or ")}).`,
      );
    }
    return parsed;
  };

  const pair = (name: string): OAuthPair | undefined => {
    const clientId = read(`${name}_CLIENT_ID`);
    const clientSecret = read(`${name}_CLIENT_SECRET`);
    if (!clientId && !clientSecret) return undefined;
    if (!clientId || !clientSecret) {
      throw new ConfigError(
        `${name}_CLIENT_ID and ${name}_CLIENT_SECRET must both be set, or neither.`,
      );
    }
    return { clientId, clientSecret };
  };

  const nodeEnv = required("NODE_ENV", "development");
  const isProd = nodeEnv === "production";

  const secret = required("BETTER_AUTH_SECRET");
  if (secret.length < MIN_SECRET_LENGTH) {
    throw new ConfigError(
      `BETTER_AUTH_SECRET must be at least ${MIN_SECRET_LENGTH} characters, and the same value the Rust API is given. Generate: openssl rand -base64 32`,
    );
  }

  const baseURL = url("BETTER_AUTH_URL", required("BETTER_AUTH_URL"), ["http:", "https:"]);
  const webURL = url("WEB_URL", required("WEB_URL", "http://localhost:3000"), ["http:", "https:"]);

  const databaseKey = read("AUTH_DATABASE_URL") ? "AUTH_DATABASE_URL" : "DATABASE_URL";
  const databaseUrl = required(databaseKey);
  url(databaseKey, databaseUrl, ["postgres:", "postgresql:"]);
  // Development shares the database with deployed instances, so queue its queries on one connection.
  const databasePoolMax = integer("DATABASE_POOL_MAX", nodeEnv === "development" ? 1 : 10);
  if (databasePoolMax < 1 || databasePoolMax > 100) {
    throw new ConfigError("DATABASE_POOL_MAX must be between 1 and 100.");
  }

  const port = integer("PORT", 4001);
  if (port < 1 || port > 65535) throw new ConfigError("PORT must be between 1 and 65535.");

  const trustedProxies = csv("TRUSTED_PROXIES").map((entry) => {
    const [address, prefix, ...rest] = entry.split("/");
    const family = isIP(address ?? "");
    const maxPrefix = family === 4 ? 32 : 128;
    const prefixValid =
      prefix === undefined || (/^\d{1,3}$/.test(prefix) && Number(prefix) <= maxPrefix);
    if (family === 0 || rest.length > 0 || !prefixValid) {
      throw new ConfigError(
        `TRUSTED_PROXIES must list IP addresses or CIDR ranges. Got "${entry}".`,
      );
    }
    return entry;
  });

  const redisUrl = read("REDIS_URL");
  const redisEnabled = read("REDIS_ENABLED", "true") === "true" && redisUrl !== undefined;
  if (redisEnabled && redisUrl) {
    url("REDIS_URL", redisUrl, ["redis:", "rediss:"]);
  }

  const emailDriver = read("EMAIL_DRIVER", isProd ? undefined : "log");
  if (emailDriver === undefined) {
    throw new ConfigError("EMAIL_DRIVER is not set. Production needs smtp or resend.");
  }
  if (emailDriver === "console") {
    throw new ConfigError(
      "EMAIL_DRIVER=console is not supported here, because it prints sign-in codes and reset links. Leave EMAIL_DRIVER unset (or log) for a redacted log, or use smtp or resend.",
    );
  }
  if (!["log", "smtp", "resend"].includes(emailDriver)) {
    throw new ConfigError(`EMAIL_DRIVER must be one of log, smtp, resend. Got "${emailDriver}".`);
  }
  if (isProd && emailDriver === "log") {
    throw new ConfigError(
      "EMAIL_DRIVER=log delivers nothing, so nobody could verify an address. Production needs smtp or resend.",
    );
  }
  if (emailDriver === "resend" && !read("RESEND_API_KEY")) {
    throw new ConfigError("EMAIL_DRIVER=resend requires RESEND_API_KEY.");
  }
  if (emailDriver === "smtp") {
    required("SMTP_HOST");
    required("SMTP_USER");
    required("SMTP_PASS");
  }

  const oauth = { google: pair("GOOGLE"), apple: pair("APPLE"), microsoft: pair("MICROSOFT") };
  const enabledSocialProviders = (Object.keys(oauth) as SocialProvider[]).filter(
    (provider) => oauth[provider] !== undefined,
  );

  return {
    nodeEnv,
    isProd,
    port,
    host: required("HOST", "127.0.0.1"),
    databaseUrl,
    databaseCaFile: read("DATABASE_CA_FILE"),
    databasePoolMax,
    trustedProxies,
    betterAuth: {
      secret,
      baseURL: baseURL.toString().replace(/\/$/, ""),
      trustedOrigins: [...new Set([...csv("BETTER_AUTH_TRUSTED_ORIGINS"), webURL.origin])],
    },
    web: { url: webURL.origin, hostname: webURL.hostname },
    oauth,
    enabledSocialProviders,
    redis: { enabled: redisEnabled, url: redisUrl ?? "" },
    email: {
      driver: emailDriver as EmailDriver,
      from: required("EMAIL_FROM", "Slatepencil <no-reply@slatepencil.byonedot.in>"),
      resendApiKey: read("RESEND_API_KEY"),
      smtp: {
        host: read("SMTP_HOST"),
        port: integer("SMTP_PORT", 587),
        secure: read("SMTP_SECURE") === "true",
        user: read("SMTP_USER"),
        pass: read("SMTP_PASS"),
      },
    },
    sso: {
      adminEmails: csv("SSO_ADMIN_EMAILS").map((entry) => entry.toLowerCase()),
      trustedOrigins: csv("SSO_TRUSTED_ORIGINS"),
    },
    s3: { endpoint: read("S3_ENDPOINT") ?? "", bucket: required("S3_BUCKET", "workspace-assets") },
  };
}
