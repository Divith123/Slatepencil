import { afterAll, beforeAll, describe, expect, it } from "vitest";
import { createLogger } from "../../src/log.js";
import { signUpAndVerify } from "../support/flow.js";
import { boot, jsonOf, testConfig, type Booted } from "../support/harness.js";
import { startCluster, type Cluster } from "../support/postgres.js";
import { inOrder } from "../support/wait.js";

const lines: string[] = [];
let cluster: Cluster;
let system: Booted;

beforeAll(async () => {
  cluster = await startCluster();
  system = boot(
    testConfig(cluster.url, {
      oauth: {
        google: { clientId: "synthetic-client-id", clientSecret: "synthetic-client-secret" },
      },
      enabledSocialProviders: ["google"],
      sso: { adminEmails: ["admin@example.test"], trustedOrigins: [] },
    }),
    createLogger({ json: true, write: (line) => lines.push(line) }),
  );
}, 120_000);

afterAll(async () => {
  await system?.close();
  await cluster?.stop();
}, 60_000);

describe("the sign-in options", () => {
  it("are listed for the web app from what is configured", async () => {
    const meta = await jsonOf(await system.browser().get("/api/meta/auth"));
    expect(meta).toEqual({
      emailPassword: true,
      emailOtp: true,
      passkey: true,
      twoFactor: true,
      sso: true,
      social: { google: true, apple: false, microsoft: false },
    });
  });

  it("start a Google sign-in without calling Google, and refuse a provider that is not set up", async () => {
    const anon = system.browser();
    const started = await anon.post("/api/auth/sign-in/social", {
      provider: "google",
      callbackURL: "http://localhost:3000/",
    });
    expect(started.status).toBe(200);
    const url = new URL(String((await jsonOf(started)).url));
    expect(`${url.origin}${url.pathname}`).toBe("https://accounts.google.com/o/oauth2/v2/auth");
    expect(url.searchParams.get("client_id")).toBe("synthetic-client-id");
    expect(url.searchParams.get("redirect_uri")).toBe(
      "http://localhost:4001/api/auth/callback/google",
    );
    expect(url.searchParams.get("code_challenge_method")).toBe("S256");
    expect(url.toString()).not.toContain("synthetic-client-secret");

    const missing = await anon.post("/api/auth/sign-in/social", {
      provider: "apple",
      callbackURL: "http://localhost:3000/",
    });
    expect(missing.status).toBe(404);
    expect((await jsonOf(missing)).code).toBe("PROVIDER_NOT_FOUND");
  });

  it("offer a passkey bound to the web app's host", async () => {
    const { browser } = await signUpAndVerify(system);
    const register = await jsonOf(await browser.get("/api/auth/passkey/generate-register-options"));
    expect(register.rp).toEqual({ name: "Slatepencil", id: "localhost" });
    const authenticate = await jsonOf(
      await system.browser().get("/api/auth/passkey/generate-authenticate-options"),
    );
    expect(authenticate.rpId).toBe("localhost");
  });

  it("let only a signed-in, listed account register an identity provider", async () => {
    const body = { providerId: "acme", issuer: "https://idp.example.test", domain: "example.test" };
    const anon = await system.browser().post("/api/auth/sso/register", body);
    expect(anon.status).toBe(401);
    expect((await jsonOf(anon)).code).toBe("SSO_SIGN_IN_REQUIRED");

    const { browser } = await signUpAndVerify(system);
    const stranger = await browser.post("/api/auth/sso/register", body);
    expect(stranger.status).toBe(403);
    expect((await jsonOf(stranger)).code).toBe("SSO_REGISTRATION_FORBIDDEN");
  });
});

describe("the protections around the library", () => {
  it("limit password sign-ins to five a minute from one address", async () => {
    const browser = system.browser();
    const attempt = () =>
      browser.post("/api/auth/sign-in/email", {
        email: "nobody@example.test",
        password: "wrong-password-1",
      });
    const first = await inOrder([1, 2, 3, 4, 5], attempt);
    expect(first.map((response) => response.status)).toEqual([401, 401, 401, 401, 401]);
    const limited = await attempt();
    expect(limited.status).toBe(429);
    expect(Number(limited.headers.get("x-retry-after"))).toBeGreaterThan(0);

    expect(await cluster.sql`select 1 from rate_limit`).not.toHaveLength(0);
    expect(
      (
        await system.browser().post("/api/auth/sign-in/email", {
          email: "nobody@example.test",
          password: "wrong-password-1",
        })
      ).status,
    ).toBe(401);
  });

  it("refuse a request that carries cookies from no origin, or from another one", async () => {
    const { browser } = await signUpAndVerify(system);
    const none = await browser.send("POST", "/api/auth/sign-out", { body: {}, origin: null });
    expect(none.status).toBe(403);
    expect((await jsonOf(none)).code).toBe("MISSING_OR_NULL_ORIGIN");

    const other = await browser.send("POST", "/api/auth/sign-out", {
      body: {},
      origin: "https://evil.example",
    });
    expect(other.status).toBe(403);
    expect(browser.cookieHeader).toContain("better-auth.session_token");
  });

  it("publish the schema but not a second reference page", async () => {
    const anon = system.browser();
    const schema = await jsonOf(await anon.get("/api/auth/open-api/generate-schema"));
    expect(Object.keys(schema.paths as object)).toContain("/sign-in/email");
    expect((await anon.get("/api/auth/reference")).status).toBe(404);
  });
});

describe("the log", () => {
  it("holds no refusal, no code, no link and no address of anyone", async () => {
    const consoleCalls: unknown[][] = [];
    const methods = ["log", "info", "warn", "error", "debug"] as const;
    const original = Object.fromEntries(methods.map((name) => [name, console[name]]));
    for (const name of methods)
      console[name] = (...args: unknown[]) => void consoleCalls.push(args);
    lines.length = 0;
    let mailed: string;
    let code: string;
    try {
      const { browser, email } = await signUpAndVerify(system);
      mailed = email;
      code = system.mail.code(email);
      await browser.post("/api/auth/update-user", { name: "" });
      await system
        .browser()
        .post("/api/auth/sign-in/email", { email, password: "wrong-password-1" });
      await system.browser().post("/api/auth/sso/register", {});
      await system
        .browser()
        .post("/api/auth/request-password-reset", { email, redirectTo: "/reset-password" });
    } finally {
      for (const name of methods) console[name] = original[name] as never;
    }

    expect(consoleCalls).toEqual([]);
    const text = lines.join("\n");
    expect(text).not.toContain(mailed);
    expect(text).not.toContain(code);
    expect(text).not.toContain("reset-password");
    expect(text).not.toContain("Give your name");
    expect(text).not.toContain("synthetic-client-secret");
  });
});
