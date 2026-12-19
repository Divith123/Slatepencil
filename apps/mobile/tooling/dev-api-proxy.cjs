const http = require("node:http");
const https = require("node:https");

function isBackendPath(path) {
  return (
    path === "/ready" ||
    path?.startsWith("/v1/") ||
    path?.startsWith("/api/auth/") ||
    path?.startsWith("/reference/")
  );
}

function unavailable(res, message) {
  res.writeHead(502, { "content-type": "text/plain; charset=utf-8" });
  res.end(message);
}

function createApiProxy(metro, configuredOrigin) {
  const origin = URL.parse(configuredOrigin ?? "");
  const valid =
    origin &&
    ["http:", "https:"].includes(origin.protocol) &&
    !origin.username &&
    !origin.password &&
    origin.pathname === "/" &&
    !origin.search &&
    !origin.hash;

  return (req, res, next) => {
    if (!isBackendPath(req.url?.split("?", 1)[0])) return metro(req, res, next);
    if (!valid)
      return unavailable(res, "Set EXPO_PUBLIC_API_URL to the API origin in the root .env.");

    const transport = origin.protocol === "https:" ? https : http;
    const request = transport.request(
      origin,
      {
        path: req.url,
        method: req.method,
        headers: { ...req.headers, host: origin.host },
      },
      (reply) => {
        res.writeHead(reply.statusCode, reply.headers);
        reply.on("error", () => res.destroy());
        reply.pipe(res);
      },
    );
    request.setTimeout(15_000, () => request.destroy());
    request.on("error", () => {
      if (res.headersSent) return res.destroy();
      return unavailable(res, "The local API did not answer. Check the API terminal.");
    });
    req.on("aborted", () => request.destroy());
    res.on("close", () => request.destroy());
    req.pipe(request);
  };
}

module.exports = { createApiProxy };
