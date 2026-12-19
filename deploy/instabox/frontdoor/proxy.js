// Front-door proxy: one public address, three machines behind it.
//
// Cloudflare Pages serves the static app and site. This proxy is used for API and health requests:
// a request goes to the machine whose turn it is in a fixed rotation, then to the other two when
// that machine is paused or in its free-plan cooldown. The rotation is deliberately shorter than
// the shortest run the platform allows, so a machine is left alone and pauses itself before it
// reaches the maximum runtime.

const HOP_BY_HOP = new Set([
  "connection",
  "keep-alive",
  "proxy-authenticate",
  "proxy-authorization",
  "te",
  "trailer",
  "transfer-encoding",
  "upgrade",
]);

const IDEMPOTENT = new Set(["GET", "HEAD", "OPTIONS"]);
const ATTEMPT_TIMEOUT_MS = 50_000;
const BODY_LIMIT = 20_000_000;

// Hashed build output and the two boot files never change under the same name. Caching them at the
// edge keeps a repeat visit off the transpacific hop to the machines.
const STATIC_ASSET =
  /^\/(?:assets\/|theme-init\.js$|boot-loader\.css$|favicon\.(?:png|ico)$|apple-touch-icon\.png$)/;
// Bump when the response shape changes so a colo does not keep serving an entry made by older code.
const CACHE_VERSION = "2";

function list(value) {
  return (value ?? "")
    .split(",")
    .map((entry) => entry.trim().replace(/\/+$/, ""))
    .filter(Boolean);
}

// Vercel sets these as environment variables. Cloudflare has no `process`, so the Pages entrypoint
// passes the same shape explicitly; a missing `process` must not throw during module evaluation.
function envConfig() {
  const env = globalThis.process?.env ?? {};
  return {
    appOrigins: list(env.SLATE_APP_ORIGINS),
    siteOrigins: list(env.SLATE_SITE_ORIGINS),
    siteHosts: list(env.SLATE_SITE_HOSTS),
    rotationMinutes: Number(env.SLATE_ROTATION_MINUTES ?? 90),
  };
}

function startIndex(count, minutes) {
  const period = Math.max(1, minutes) * 60_000;
  return ((Math.floor(Date.now() / period) % count) + count) % count;
}

function publicHost(request) {
  return (request.headers.get("host") ?? new URL(request.url).host).toLowerCase();
}

function requestHeaders(request, host, body) {
  const headers = new Headers();
  for (const [name, value] of request.headers) {
    const key = name.toLowerCase();
    if (HOP_BY_HOP.has(key) || key === "host" || key === "content-length") continue;
    if (key === "x-slate-host" || key === "x-forwarded-host") continue;
    if (key.startsWith("x-vercel-")) continue;
    headers.set(key, value);
  }
  // Caddy should hand over the bytes themselves. The edge compresses for the browser; asking the
  // origin for a second encoding only gives `fetch` something to undo, and its response headers
  // would then describe bytes that no longer exist.
  headers.set("accept-encoding", "identity");
  // Caddy hands these to the API; a machine reached directly has neither, which is also correct.
  headers.set("x-slate-host", host);
  headers.set("x-forwarded-host", host);
  headers.set("x-forwarded-proto", "https");
  if (body) headers.set("content-length", String(body.byteLength));
  return headers;
}

function responseHeaders(upstream, origin, host) {
  const headers = new Headers();
  for (const [name, value] of upstream.headers) {
    const key = name.toLowerCase();
    if (HOP_BY_HOP.has(key) || key === "set-cookie") continue;
    // `fetch` has already decoded the body. Passing the origin's encoding or length through
    // would tell the browser to decode plain bytes, which leaves the page blank.
    if (key === "content-encoding" || key === "content-length") continue;
    // Every response is decoded once here and compressed once by Cloudflare for the browser, so
    // `Vary: Accept-Encoding` no longer describes this response and would only split the edge cache.
    if (key === "vary") continue;
    headers.append(name, value);
  }
  // fetch keeps several Set-Cookie values apart; Headers would join them into one broken line.
  for (const cookie of upstream.headers.getSetCookie?.() ?? []) {
    headers.append("set-cookie", cookie);
  }
  const location = upstream.headers.get("location");
  if (location) {
    try {
      const parsed = new URL(location, origin);
      if (parsed.origin === origin) {
        const publicOrigin = `https://${host}`;
        headers.set("location", `${publicOrigin}${parsed.pathname}${parsed.search}${parsed.hash}`);
      }
    } catch {
      // A Location the URL parser cannot read is passed through unchanged.
    }
  }
  return headers;
}

function retryable(response, method) {
  if (response.status === 409 || response.status === 502 || response.status === 503) return true;
  // A gateway timeout may have reached the app, so a write is not repeated.
  return response.status === 504 && IDEMPOTENT.has(method);
}

// A refused or unroutable connection never reached the app, so a write may safely try again. A
// timeout may have, so only idempotent requests are repeated after one.
function neverReached(error) {
  const code = error?.cause?.code;
  return ["ECONNREFUSED", "ENOTFOUND", "EAI_AGAIN", "EHOSTUNREACH", "ENETUNREACH"].includes(code);
}

function isApiRequest(request, url) {
  if (/^\/(v1|ims|api)(\/|$)/.test(url.pathname)) return true;
  if (url.pathname === "/health" || url.pathname === "/ready") return true;
  return (request.headers.get("accept") ?? "").includes("application/json");
}

function unavailable(request, url, retryAfter) {
  const headers = {
    "cache-control": "no-store",
    "retry-after": String(retryAfter),
    "x-slate-frontdoor": "unavailable",
  };
  if (isApiRequest(request, url)) {
    return new Response(
      JSON.stringify({ error: "Slatepencil is starting. Try again in a minute." }),
      { status: 503, headers: { ...headers, "content-type": "application/json; charset=utf-8" } },
    );
  }
  const page = `<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<meta http-equiv="refresh" content="20"><title>Slatepencil is starting</title>
<style>body{margin:0;min-height:100vh;display:grid;place-items:center;background:#f7f5f0;color:#24211c;font:16px/1.6 system-ui,sans-serif}main{max-width:28rem;padding:2rem;text-align:center}h1{font-size:1.35rem;margin:0 0 .6rem}p{margin:0 0 1rem;color:#5b554a}a{color:#24211c}</style>
</head><body><main><h1>Slatepencil is starting</h1>
<p>This page refreshes itself in a few seconds.</p><p><a href="">Try again now</a></p></main></body></html>`;
  return new Response(page, {
    status: 503,
    headers: { ...headers, "content-type": "text/html; charset=utf-8" },
  });
}

async function forward(request, origin, body, host) {
  const url = new URL(request.url);
  const target = new URL(`${url.pathname}${url.search}`, origin);
  return fetch(target, {
    method: request.method,
    headers: requestHeaders(request, host, body),
    body: body && request.method !== "GET" && request.method !== "HEAD" ? body : undefined,
    redirect: "manual",
    signal: AbortSignal.timeout(ATTEMPT_TIMEOUT_MS),
  });
}

export default async function proxy(request, config = envConfig(), ctx) {
  const url = new URL(request.url);
  const host = publicHost(request);
  const isSite = config.siteHosts.includes(host);
  const origins = isSite ? config.siteOrigins : config.appOrigins;
  const cache = globalThis.caches?.default;
  // The key stays the public URL so a cached page is the page the browser asked for, but it carries
  // no cookies or encoding of its own.
  const cacheKey = cache
    ? new Request(`${url.origin}${url.pathname}?slate-cache=${CACHE_VERSION}`)
    : null;

  if (cache && cacheKey && request.method === "GET" && STATIC_ASSET.test(url.pathname)) {
    const hit = await cache.match(cacheKey);
    if (hit) {
      const headers = new Headers(hit.headers);
      headers.set("x-slate-cache", "hit");
      return new Response(hit.body, { status: hit.status, statusText: hit.statusText, headers });
    }
  }

  if (origins.length === 0) {
    return new Response("This front door has no origins configured.", {
      status: 500,
      headers: { "cache-control": "no-store", "content-type": "text/plain; charset=utf-8" },
    });
  }

  const body =
    request.method === "GET" || request.method === "HEAD" ? null : await request.arrayBuffer();
  if (body && body.byteLength > BODY_LIMIT) {
    return new Response(JSON.stringify({ error: "That upload is too large for this address." }), {
      status: 413,
      headers: { "cache-control": "no-store", "content-type": "application/json; charset=utf-8" },
    });
  }

  const start = startIndex(origins.length, config.rotationMinutes ?? 90);
  let last = "the origin did not answer";
  for (let step = 0; step < origins.length; step += 1) {
    const origin = origins[(start + step) % origins.length];
    let upstream;
    try {
      upstream = await forward(request, origin, body, host);
    } catch (error) {
      last = error instanceof Error ? error.message : "the origin did not answer";
      if (IDEMPOTENT.has(request.method) || neverReached(error)) continue;
      return new Response(
        JSON.stringify({
          error: "The request may not have completed. Reload to check before trying again.",
        }),
        {
          status: 502,
          headers: {
            "cache-control": "no-store",
            "content-type": "application/json; charset=utf-8",
          },
        },
      );
    }

    if (retryable(upstream, request.method)) {
      last = `the origin answered ${upstream.status}`;
      await upstream.body?.cancel().catch(() => undefined);
      continue;
    }

    const response = new Response(upstream.body, {
      status: upstream.status,
      statusText: upstream.statusText,
      headers: responseHeaders(upstream, origin, host),
    });
    if (
      cache &&
      cacheKey &&
      ctx?.waitUntil &&
      request.method === "GET" &&
      STATIC_ASSET.test(url.pathname) &&
      response.status === 200 &&
      !response.headers.has("set-cookie")
    ) {
      const headers = new Headers(response.headers);
      headers.set("cache-control", "public, max-age=31536000, immutable");
      ctx.waitUntil(
        cache.put(cacheKey, new Response(response.clone().body, { status: 200, headers })),
      );
      response.headers.set("x-slate-cache", "miss");
    }
    return response;
  }

  console.warn(`every origin failed: ${last}`);
  return unavailable(request, url, 30);
}
