import assert from "node:assert/strict";
import worker from "./pages/_worker.js";

function makeAssets(files) {
  return {
    async fetch(request) {
      const path = new URL(request.url).pathname;
      if (!(path in files)) return new Response("not found", { status: 404 });
      const file = files[path];
      return new Response(request.method === "HEAD" ? null : file.body, {
        status: 200,
        headers: { "content-type": file.type },
      });
    },
  };
}

const env = {
  ASSETS: makeAssets({
    "/index.html": { body: "<!doctype html><div id=root></div>", type: "text/html" },
    "/assets/app.js": { body: "console.log(1)", type: "text/javascript" },
    "/robots.txt": { body: "User-agent: *\nDisallow: /\n", type: "text/plain" },
  }),
};
const ctx = { waitUntil() {} };
const call = (path, init = {}) =>
  worker.fetch(new Request(`https://slatepencil.byonedot.in${path}`, init), env, ctx);

// App routes get the shell with noindex, so a deep link works and never competes with the site.
let response = await call("/login");
assert.equal(response.status, 200);
assert.match(await response.text(), /id=root/);
assert.equal(response.headers.get("x-robots-tag"), "noindex, nofollow");
assert.equal(response.headers.get("cache-control"), "no-cache");

response = await call("/login", { method: "HEAD" });
assert.equal(response.status, 200);
assert.equal(await response.text(), "");
assert.equal(response.headers.get("x-robots-tag"), "noindex, nofollow");

// Existing files are served as-is.
response = await call("/robots.txt");
assert.equal(response.status, 200);
assert.equal(await response.text(), "User-agent: *\nDisallow: /\n");

// Missing files and hashed assets are real 404s, not the SPA shell.
for (const path of [
  "/missing.png",
  "/sitemap.xml",
  "/llms.txt",
  "/favicon.ico",
  "/assets/gone.js",
]) {
  response = await call(path);
  assert.equal(response.status, 404, path);
  assert.doesNotMatch(await response.text(), /id=root/, path);
}

console.log("pages worker tests passed");
