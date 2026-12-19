import { describe, expect, it } from "vitest";
import type { Auth } from "../../src/auth.js";
import { createHandler } from "../../src/http/handler.js";
import { createLogger } from "../../src/log.js";

const WEB = "https://app.example.test";

interface Setup {
  isProd?: boolean;
  trustedProxies?: string[];
  ready?: boolean;
  answer?: (request: Request) => Response | Promise<Response>;
}

function setup({ isProd = true, trustedProxies = [], ready = true, answer }: Setup = {}) {
  const seen: Request[] = [];
  const lines: string[] = [];
  const auth: Pick<Auth, "handler"> = {
    handler: async (request) => {
      seen.push(request);
      return answer ? answer(request) : Response.json({ ok: true });
    },
  };
  const handle = createHandler({
    auth,
    config: {
      isProd,
      trustedProxies,
      betterAuth: { secret: "unused", baseURL: "https://api.example.test", trustedOrigins: [WEB] },
      enabledSocialProviders: ["google"],
    },
    logger: createLogger({ json: true, write: (line) => lines.push(line) }),
    ready: () => Promise.resolve(ready),
  });
  const call = (path: string, init: RequestInit = {}, peer: string | null = "203.0.113.7") =>
    handle(new Request(`https://api.example.test${path}`, init), peer);
  return { call, seen, lines };
}

describe("the routes that are not better-auth's", () => {
  it("answers /health without asking the database", async () => {
    const { call, seen } = setup({ ready: false });
    const response = await call("/health");
    expect(response.status).toBe(200);
    expect(await response.json()).toEqual({ status: "ok" });
    expect((await call("/health", { method: "HEAD" })).status).toBe(200);
    expect(seen).toHaveLength(0);
  });

  it("answers /ready from the database", async () => {
    expect((await setup({ ready: true }).call("/ready")).status).toBe(200);
    expect((await setup({ ready: false }).call("/ready")).status).toBe(503);
  });

  it("tells the web app which sign-in options this deployment can finish", async () => {
    const response = await setup().call("/api/meta/auth");
    expect(await response.json()).toEqual({
      emailPassword: true,
      emailOtp: true,
      passkey: true,
      twoFactor: true,
      sso: true,
      social: { google: true, apple: false, microsoft: false },
    });
  });

  it("answers anything else with a 404 in the API's error shape", async () => {
    const { call, seen } = setup();
    const missing = [
      ["/", "GET"],
      ["/api/auth", "GET"],
      ["/api/auth/ok", "PUT"],
      ["/api/auth/ok", "DELETE"],
      ["/v1/anything", "GET"],
    ] as const;
    const responses = await Promise.all(missing.map(([path, method]) => call(path, { method })));
    expect(responses.map((response) => response.status)).toEqual([404, 404, 404, 404, 404]);
    const bodies = await Promise.all(responses.map((response) => response.json()));
    for (const body of bodies) {
      expect(body).toEqual({ statusCode: 404, error: "Not Found", message: "Not found." });
    }
    expect(seen).toHaveLength(0);
  });
});

describe("every answer", () => {
  it("names its request, keeping a plain id from the gateway and replacing anything else", async () => {
    const { call } = setup();
    expect(
      (await call("/health", { headers: { "x-request-id": "gateway-id-0001" } })).headers.get(
        "x-request-id",
      ),
    ).toBe("gateway-id-0001");
    const bad = ["short", "has spaces in it", "<script>alert(1)</script>", "x".repeat(65)];
    const answers = await Promise.all(
      bad.map((id) => call("/health", { headers: { "x-request-id": id } })),
    );
    answers.forEach((answer, index) => {
      const id = answer.headers.get("x-request-id");
      expect(id).not.toBe(bad[index]);
      expect(id).toMatch(/^[0-9a-f-]{36}$/);
    });
  });

  it("is never rendered inline and never leaks a referrer", async () => {
    const headers = (await setup().call("/health")).headers;
    expect(headers.get("x-content-type-options")).toBe("nosniff");
    expect(headers.get("referrer-policy")).toBe("no-referrer");
    expect(headers.get("x-frame-options")).toBe("DENY");
  });
});

describe("origins", () => {
  it("let a trusted page read the answer, cookies included", async () => {
    const response = await setup().call("/api/auth/ok", { headers: { origin: WEB } });
    expect(response.headers.get("access-control-allow-origin")).toBe(WEB);
    expect(response.headers.get("access-control-allow-credentials")).toBe("true");
    expect(response.headers.get("access-control-expose-headers")).toBe("Set-Cookie,X-Request-Id");
    expect(response.headers.get("vary")).toBe("Origin");
  });

  it("turn away any other page before better-auth sees the request", async () => {
    const { call, seen } = setup();
    const response = await call("/api/auth/sign-out", {
      method: "POST",
      headers: { origin: "https://evil.example" },
    });
    expect(response.status).toBe(403);
    expect(response.headers.get("access-control-allow-origin")).toBeNull();
    expect(seen).toHaveLength(0);
  });

  it("let a request with no Origin through, because a server or a native app sends none", async () => {
    expect((await setup().call("/api/auth/ok")).status).toBe(200);
  });

  it("allow a local page only while developing", async () => {
    const local = { headers: { origin: "http://localhost:3000" } };
    expect((await setup({ isProd: false }).call("/health", local)).status).toBe(200);
    expect((await setup({ isProd: true }).call("/health", local)).status).toBe(403);
    const loopback = { headers: { origin: "http://127.0.0.1:5173" } };
    expect((await setup({ isProd: false }).call("/health", loopback)).status).toBe(200);
    const lookalike = { headers: { origin: "http://localhost.evil.example" } };
    expect((await setup({ isProd: false }).call("/health", lookalike)).status).toBe(403);
  });

  it("answer a preflight without troubling better-auth", async () => {
    const { call, seen } = setup();
    const response = await call("/api/auth/sign-in/email", {
      method: "OPTIONS",
      headers: { origin: WEB, "access-control-request-method": "POST" },
    });
    expect(response.status).toBe(204);
    expect(response.headers.get("access-control-allow-origin")).toBe(WEB);
    expect(response.headers.get("access-control-allow-methods")).toBe(
      "GET,HEAD,PUT,PATCH,POST,DELETE,OPTIONS",
    );
    expect(response.headers.get("access-control-allow-headers")).toContain("X-Workspace-Id");
    expect(seen).toHaveLength(0);
  });
});

describe("what better-auth is handed", () => {
  it("carries the body untouched", async () => {
    const { call, seen } = setup({
      answer: async (request) => Response.json(await request.json()),
    });
    const response = await call("/api/auth/sign-in/email", {
      method: "POST",
      headers: { "content-type": "application/json", origin: WEB },
      body: JSON.stringify({ email: "a@example.test", password: "p" }),
    });
    expect(await response.json()).toEqual({ email: "a@example.test", password: "p" });
    expect(seen).toHaveLength(1);
  });

  it("names the client by its socket address, whatever the headers claim", async () => {
    const { call, seen } = setup();
    await call("/api/auth/ok", {
      headers: { "x-forwarded-for": "1.2.3.4", "x-real-ip": "5.6.7.8", forwarded: "for=9.9.9.9" },
    });
    const sent = seen[0]?.headers;
    expect(sent?.get("x-forwarded-for")).toBe("203.0.113.7");
    expect(sent?.has("x-real-ip")).toBe(false);
    expect(sent?.has("forwarded")).toBe(false);
  });

  it("believes the forwarded chain only behind a listed proxy", async () => {
    const { call, seen } = setup({ trustedProxies: ["203.0.113.0/24"] });
    await call("/api/auth/ok", { headers: { "x-forwarded-for": "198.51.100.5" } });
    expect(seen[0]?.headers.get("x-forwarded-for")).toBe("198.51.100.5");
  });

  it("carries no address at all when the socket has none", async () => {
    const { call, seen } = setup();
    await call("/api/auth/ok", { headers: { "x-forwarded-for": "1.2.3.4" } }, null);
    expect(seen[0]?.headers.has("x-forwarded-for")).toBe(false);
  });

  it("gives back every Set-Cookie line, not one folded line", async () => {
    const { call } = setup({
      answer: () => {
        const headers = new Headers();
        headers.append("set-cookie", "a=1; Path=/; HttpOnly");
        headers.append("set-cookie", "b=2; Path=/; HttpOnly");
        return new Response(null, { status: 200, headers });
      },
    });
    const response = await call("/api/auth/ok");
    expect(response.headers.getSetCookie()).toEqual([
      "a=1; Path=/; HttpOnly",
      "b=2; Path=/; HttpOnly",
    ]);
  });
});

describe("a failure inside better-auth", () => {
  it("is a plain 500 for the caller and a trimmed line in the log", async () => {
    const { call, lines } = setup({
      answer: () => {
        throw new Error("connect ECONNREFUSED while handling token-12345");
      },
    });
    const response = await call("/api/auth/reset-password/token-12345", { method: "POST" });
    expect(response.status).toBe(500);
    const body = JSON.stringify(await response.json());
    expect(body).not.toContain("ECONNREFUSED");
    expect(lines).toHaveLength(1);
    const logged = JSON.parse(lines[0] ?? "{}") as Record<string, string>;
    expect(logged.route).toBe("/api/auth/reset-password");
    expect(lines[0]).not.toContain("token-12345/");
    expect(logged.error).toContain("ECONNREFUSED");
  });
});
