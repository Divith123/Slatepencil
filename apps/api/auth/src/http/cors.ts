const ALLOWED_METHODS = ["GET", "HEAD", "PUT", "PATCH", "POST", "DELETE", "OPTIONS"];

const ALLOWED_HEADERS = [
  "Content-Type",
  "Authorization",
  "Cookie",
  "X-Requested-With",
  "Origin",
  "Accept",
  // The browser-side check driver sets its own client IP per request so per-IP rate limits never
  // collide between its scenarios.
  "X-Forwarded-For",
  // Which institution the tab is showing; the sign-in host ignores it but the web client sends it.
  "X-Workspace-Id",
  // Which version of the API the client was written for.
  "X-Api-Version",
];

const EXPOSED_HEADERS = ["Set-Cookie", "X-Request-Id"];

/**
 * Whether a browser page at `origin` may call this process: the origins listed in the settings,
 * and while developing any localhost page. A request with no Origin (a server, a native app) is
 * not a browser cross-site request, so it is let through here; better-auth still checks the
 * origin of every request that carries cookies.
 */
export function isAllowedOrigin(
  origin: string | null,
  settings: { trustedOrigins: readonly string[]; isProd: boolean },
): boolean {
  if (origin === null) return true;
  if (settings.trustedOrigins.includes(origin)) return true;
  return (
    !settings.isProd &&
    (/^http:\/\/(?:[a-z0-9-]+\.)*localhost(?::\d+)?$/.test(origin) ||
      /^http:\/\/127\.0\.0\.1(?::\d+)?$/.test(origin))
  );
}

/** The headers that let a browser at an allowed `origin` read the response, cookies included. */
export function corsHeaders(origin: string, preflight: boolean): Headers {
  const headers = new Headers({
    "access-control-allow-origin": origin,
    "access-control-allow-credentials": "true",
    vary: "Origin",
  });
  if (preflight) {
    headers.set("access-control-allow-methods", ALLOWED_METHODS.join(","));
    headers.set("access-control-allow-headers", ALLOWED_HEADERS.join(","));
  } else {
    headers.set("access-control-expose-headers", EXPOSED_HEADERS.join(","));
  }
  return headers;
}
