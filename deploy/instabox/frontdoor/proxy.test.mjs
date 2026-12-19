import http from "node:http";
import assert from "node:assert/strict";
import zlib from "node:zlib";
import proxy from "./proxy.js";

function listen(handler) {
  return new Promise((resolve) => {
    const server = http.createServer(handler);
    server.listen(0, "127.0.0.1", () => resolve(server));
  });
}

async function call(url, init = {}) {
  return proxy(new Request(url, init));
}

const seen = [];
const bad = await listen((req, res) => {
  res.writeHead(409, { "retry-after": "60", "content-type": "text/plain" });
  res.end("cooldown");
});
const good = await listen((req, res) => {
  let body = "";
  req.on("data", (chunk) => (body += chunk));
  req.on("end", () => {
    seen.push({
      method: req.method,
      url: req.url,
      host: req.headers["x-slate-host"],
      forwarded: req.headers["x-forwarded-host"],
      cookie: req.headers.cookie,
      acceptEncoding: req.headers["accept-encoding"],
      body,
    });
    if (req.url === "/compressed") {
      const page = zlib.gzipSync("<h1>compressed page</h1>");
      res.writeHead(200, {
        "content-type": "text/html",
        "content-encoding": "gzip",
        "content-length": String(page.length),
      });
      res.end(page);
      return;
    }
    res.setHeader("set-cookie", ["a=1; Path=/", "b=2; Path=/"]);
    res.setHeader("vary", "Accept-Encoding");
    res.writeHead(302, {
      location: `http://127.0.0.1:${good.address().port}/after`,
      "content-type": "text/plain",
    });
    res.end(`ok ${req.url}`);
  });
});
const site = await listen((req, res) => {
  res.writeHead(200, { "content-type": "text/html" });
  res.end("site");
});

const origin = (server) => `http://127.0.0.1:${server.address().port}`;
const dead = `http://127.0.0.1:65500`;
process.env.SLATE_APP_ORIGINS = `${origin(bad)},${origin(good)}`;
process.env.SLATE_SITE_ORIGINS = origin(site);
process.env.SLATE_SITE_HOSTS = "www.slatepencil.byonedot.in";
process.env.SLATE_ROTATION_MINUTES = "90";
Date.now = () => 0;

let response = await call("https://slatepencil.byonedot.in/students?page=2", {
  headers: { host: "slatepencil.byonedot.in", cookie: "session=1" },
});
assert.equal(response.status, 302);
assert.equal(await response.text(), "ok /students?page=2");
assert.deepEqual(seen.at(-1), {
  method: "GET",
  url: "/students?page=2",
  host: "slatepencil.byonedot.in",
  forwarded: "slatepencil.byonedot.in",
  cookie: "session=1",
  acceptEncoding: "identity",
  body: "",
});
assert.deepEqual(response.headers.getSetCookie(), ["a=1; Path=/", "b=2; Path=/"]);
assert.equal(response.headers.get("vary"), null);
assert.equal(response.headers.get("location"), "https://slatepencil.byonedot.in/after");

seen.length = 0;
response = await call("https://slatepencil.byonedot.in/v1/students", {
  method: "POST",
  headers: { host: "slatepencil.byonedot.in", "content-type": "application/json" },
  body: JSON.stringify({ name: "Ada" }),
});
assert.equal(response.status, 302);
assert.equal(seen.at(-1).body, JSON.stringify({ name: "Ada" }));
assert.equal(seen.at(-1).method, "POST");

response = await call("https://www.slatepencil.byonedot.in/about", {
  headers: { host: "www.slatepencil.byonedot.in" },
});
assert.equal(response.status, 200);
assert.equal(await response.text(), "site");

// The origin may compress anyway; fetch decodes it, so its headers must not describe the decoded
// body. A browser that trusted them would fail to decode the page and show nothing.
response = await call("https://slatepencil.byonedot.in/compressed", {
  headers: { host: "slatepencil.byonedot.in" },
});
assert.equal(response.status, 200);
assert.equal(response.headers.get("content-encoding"), null);
assert.equal(response.headers.get("content-length"), null);
assert.equal(await response.text(), "<h1>compressed page</h1>");

// A connection that never reached a machine is retried even for a write; a timeout is not.
seen.length = 0;
process.env.SLATE_APP_ORIGINS = `${dead},${origin(good)}`;
response = await call("https://slatepencil.byonedot.in/api/auth/sign-in/email", {
  method: "POST",
  headers: { host: "slatepencil.byonedot.in", "content-type": "application/json" },
  body: JSON.stringify({ email: "ada@example.com" }),
});
assert.equal(response.status, 302);
assert.equal(seen.at(-1).body, JSON.stringify({ email: "ada@example.com" }));

process.env.SLATE_APP_ORIGINS = origin(bad);
response = await call("https://slatepencil.byonedot.in/v1/students", {
  headers: { host: "slatepencil.byonedot.in", accept: "application/json" },
});
assert.equal(response.status, 503);
assert.match(response.headers.get("content-type"), /application\/json/);

response = await call("https://slatepencil.byonedot.in/login", {
  headers: { host: "slatepencil.byonedot.in" },
});
assert.equal(response.status, 503);
assert.match(response.headers.get("content-type"), /text\/html/);
assert.match(await response.text(), /Slatepencil is starting/);

bad.close();
good.close();
site.close();
console.log("frontdoor tests passed");
