const assert = require("node:assert/strict");
const { once } = require("node:events");
const { createServer } = require("node:http");
const { test } = require("node:test");
const { createApiProxy } = require("./dev-api-proxy.cjs");

async function listen(handler, context) {
  const server = createServer(handler);
  server.listen(0, "127.0.0.1");
  await once(server, "listening");
  context.after(() => server.close());
  return `http://127.0.0.1:${server.address().port}`;
}

test("forwards the auth route, body, cookie and response cookie headers", async (context) => {
  const upstream = await listen(async (req, res) => {
    assert.equal(req.url, "/api/auth/sign-in/email?source=expo");
    assert.equal(req.method, "POST");
    assert.equal(req.headers.cookie, "old=session");
    assert.equal(req.headers["expo-origin"], "slatepencil://");
    let body = "";
    for await (const chunk of req) body += chunk;
    assert.equal(body, "{}");
    res.writeHead(401, { "set-cookie": ["first=one; Path=/", "second=two; Path=/"] });
    res.end("auth response");
  }, context);
  const origin = await listen(
    createApiProxy(() => assert.fail(), upstream),
    context,
  );
  const response = await fetch(`${origin}/api/auth/sign-in/email?source=expo`, {
    method: "POST",
    headers: { cookie: "old=session", "expo-origin": "slatepencil://" },
    body: "{}",
  });
  assert.equal(response.status, 401);
  assert.deepEqual(response.headers.getSetCookie(), ["first=one; Path=/", "second=two; Path=/"]);
  assert.equal(await response.text(), "auth response");
});

test("keeps Metro routes available when the API origin is missing", async (context) => {
  const origin = await listen(
    createApiProxy((_, res) => res.end("metro")),
    context,
  );
  const ready = await fetch(`${origin}/ready`);
  assert.equal(ready.status, 502);
  assert.match(await ready.text(), /EXPO_PUBLIC_API_URL/);
  const bundle = await fetch(`${origin}/index.bundle`);
  assert.equal(await bundle.text(), "metro");
});
