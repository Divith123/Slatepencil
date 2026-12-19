// Cloudflare Pages entrypoint. The proxy logic is shared with the local test runner; only the
// configuration source differs.
//
// Static files are served from this Pages project. Only the API and the health probes go to the
// machines, so a first visit does not cross the Pacific for every JavaScript chunk.
//
// These are the published port URLs from each machine's /data/slatepencil/deploy/public. They stay
// the same while a machine is paused; update them here and redeploy if Instabox ever recreates a
// machine under a new id.
import proxy from "../proxy.js";

const config = {
  appOrigins: [
    "https://3000-agq3itbovgli4ii6bycycxqhse.instabox.tech",
    "https://3000-agq3itvu57qaiva747skurh6ce.instabox.tech",
    "https://3000-agq3irrbkx3d4u55iryblt5rni.instabox.tech",
  ],
  siteOrigins: [
    "https://3001-agq3itbovgli4ii6bycycxqhse.instabox.tech",
    "https://3001-agq3itvu57qaiva747skurh6ce.instabox.tech",
    "https://3001-agq3irrbkx3d4u55iryblt5rni.instabox.tech",
  ],
  siteHosts: ["www.slatepencil.byonedot.in"],
  rotationMinutes: 90,
};

const API_PATH = /^\/(?:api|v1|ims)(?:\/|$)/;
// A path whose last segment has a file extension is a missing file, not an app route.
const FILE_PATH = /\.[a-z0-9]+$/i;
// The app shell is never a landing page; the public site owns search results.
const APP_HTML_HEADERS = {
  "cache-control": "no-cache",
  "x-robots-tag": "noindex, nofollow",
};

export default {
  async fetch(request, env, ctx) {
    const url = new URL(request.url);
    const host = (request.headers.get("host") ?? url.host).toLowerCase();
    const isSite = config.siteHosts.includes(host);

    if (!isSite && env.ASSETS) {
      if (API_PATH.test(url.pathname) || url.pathname === "/health" || url.pathname === "/ready") {
        return proxy(request, config, ctx);
      }
      if (request.method === "GET" || request.method === "HEAD") {
        const asset = await env.ASSETS.fetch(request);
        if (asset.status !== 404) return asset;
        // The app is a single-page app: a path such as /login is not a file, so serve its shell.
        // Missing assets and file paths such as /robots.txt or /favicon.ico stay real 404s so a
        // broken build or crawler request is visible instead of being masked by the shell.
        const isFile =
          url.pathname.startsWith("/assets/") ||
          FILE_PATH.test(url.pathname.split("/").pop() ?? "");
        if (!isFile) {
          const fallback = await env.ASSETS.fetch(
            new Request(new URL("/index.html", url), {
              method: request.method,
              headers: request.headers,
            }),
          );
          if (fallback.status === 200) {
            const headers = new Headers(fallback.headers);
            for (const [name, value] of Object.entries(APP_HTML_HEADERS)) headers.set(name, value);
            return new Response(request.method === "HEAD" ? null : fallback.body, {
              status: 200,
              headers,
            });
          }
        }
        return asset;
      }
    }

    return proxy(request, config, ctx);
  },
};
