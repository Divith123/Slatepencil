import { randomUUID } from "node:crypto";
import type { Auth } from "../auth.js";
import type { AuthConfig } from "../config.js";
import { describeError, type Logger } from "../log.js";
import { createClientIpResolver, withClientIp } from "./client-ip.js";
import { corsHeaders, isAllowedOrigin } from "./cors.js";

export interface HandlerDependencies {
  auth: Pick<Auth, "handler">;
  config: Pick<AuthConfig, "isProd" | "betterAuth" | "trustedProxies" | "enabledSocialProviders">;
  logger: Logger;
  /** Whether the database answers; behind `/ready`, not `/health`. */
  ready: () => Promise<boolean>;
}

const json = (status: number, body: unknown): Response =>
  new Response(JSON.stringify(body), {
    status,
    headers: { "content-type": "application/json; charset=utf-8" },
  });

const failure = (status: number, error: string, message: string): Response =>
  json(status, { statusCode: status, error, message });

/** At most the first three segments: a reset token travels in the path, so the rest is never logged. */
const routeOf = (pathname: string): string => pathname.split("/").slice(0, 4).join("/");

/** Copies an answer and adds what every answer carries. `Set-Cookie` lines are kept apart. */
function decorate(response: Response, id: string, origin: string | null): Response {
  const headers = new Headers();
  response.headers.forEach((value, key) => {
    if (key !== "set-cookie") headers.append(key, value);
  });
  for (const cookie of response.headers.getSetCookie()) headers.append("set-cookie", cookie);
  headers.set("x-request-id", id);
  // This process serves no markup, so nothing it sends should ever be rendered inline.
  headers.set("x-content-type-options", "nosniff");
  headers.set("referrer-policy", "no-referrer");
  headers.set("x-frame-options", "DENY");
  if (origin !== null) {
    corsHeaders(origin, false).forEach((value, key) => headers.set(key, value));
  }
  return new Response(response.body, {
    status: response.status,
    statusText: response.statusText,
    headers,
  });
}

/**
 * Everything between the socket and better-auth: who is calling, which origins may, the headers
 * every answer carries, and the few routes that are not better-auth's. The server (`main.ts`) and
 * the tests drive this one function, so both exercise the same wiring.
 */
export function createHandler({ auth, config, logger, ready }: HandlerDependencies) {
  const resolveClientIp = createClientIpResolver(config.trustedProxies);
  const originRules = { trustedOrigins: config.betterAuth.trustedOrigins, isProd: config.isProd };

  /** Which sign-in methods this deployment can finish, so the web app draws only those. */
  const authMeta = {
    emailPassword: true,
    emailOtp: true,
    passkey: true,
    twoFactor: true,
    sso: true,
    social: {
      google: config.enabledSocialProviders.includes("google"),
      apple: config.enabledSocialProviders.includes("apple"),
      microsoft: config.enabledSocialProviders.includes("microsoft"),
    },
  };

  async function route(request: Request, peer: string | null, pathname: string): Promise<Response> {
    const { method } = request;
    if (pathname === "/health" && (method === "GET" || method === "HEAD")) {
      return json(200, { status: "ok" });
    }
    if (pathname === "/ready" && method === "GET") {
      return (await ready())
        ? json(200, { status: "ready" })
        : json(503, { status: "unavailable" });
    }
    if (pathname === "/api/meta/auth" && method === "GET") return json(200, authMeta);
    if (pathname.startsWith("/api/auth/") && (method === "GET" || method === "POST")) {
      // The headers are edited on the request itself: `new Request(request, { headers })` keeps the
      // original headers when the new set is empty, which would keep a claimed address.
      withClientIp(request.headers, resolveClientIp(peer, request.headers.get("x-forwarded-for")));
      return auth.handler(request);
    }
    return failure(404, "Not Found", "Not found.");
  }

  return async function handle(request: Request, peer: string | null): Promise<Response> {
    // An id from the gateway is kept when it is a plain token; anything else a client could send is
    // replaced, so a report from a person can be matched to a log line.
    const sent = request.headers.get("x-request-id");
    const id = sent !== null && /^[\w.-]{8,64}$/.test(sent) ? sent : randomUUID();
    const origin = request.headers.get("origin");

    if (!isAllowedOrigin(origin, originRules)) {
      return decorate(failure(403, "Forbidden", "Origin not allowed."), id, null);
    }

    if (
      origin !== null &&
      request.method === "OPTIONS" &&
      request.headers.has("access-control-request-method")
    ) {
      const headers = corsHeaders(origin, true);
      headers.set("x-request-id", id);
      return new Response(null, { status: 204, headers });
    }

    const { pathname } = new URL(request.url);
    try {
      return decorate(await route(request, peer, pathname), id, origin);
    } catch (error) {
      logger.error("request failed", {
        id,
        method: request.method,
        route: routeOf(pathname),
        error: describeError(error),
      });
      return decorate(
        failure(500, "Internal Server Error", "Something went wrong. Try again in a moment."),
        id,
        origin,
      );
    }
  };
}
