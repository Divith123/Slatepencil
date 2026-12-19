import { afterAll, beforeAll, describe, expect, it } from "vitest";
import { SECURE_SESSION_COOKIE, SESSION_COOKIE, verifySessionCookie } from "../support/cookie.js";
import { signIn, signUpAndVerify, storedToken, sessionOf, freshEmail } from "../support/flow.js";
import {
  boot,
  jsonOf,
  TEST_PASSWORD,
  TEST_SECRET,
  testConfig,
  type Booted,
} from "../support/harness.js";
import { startCluster, type Cluster } from "../support/postgres.js";

let cluster: Cluster;
let dev: Booted;
let prod: Booted;

beforeAll(async () => {
  cluster = await startCluster();
  dev = boot(testConfig(cluster.url));
  prod = boot(testConfig(cluster.url, { isProd: true }));
}, 120_000);

afterAll(async () => {
  await dev?.close();
  await prod?.close();
  await cluster?.stop();
}, 60_000);

describe("signing up, verifying, signing in and signing out", () => {
  it("walks the whole life of a session on a real database", async () => {
    const email = freshEmail();
    const browser = dev.browser();

    const signUp = await browser.post("/api/auth/sign-up/email", {
      name: "Asha Rao",
      email,
      password: TEST_PASSWORD,
    });
    expect(signUp.status).toBe(200);
    expect(browser.cookie(SESSION_COOKIE)).toBeUndefined();

    const early = await browser.post("/api/auth/sign-in/email", { email, password: TEST_PASSWORD });
    expect(early.status).toBe(403);
    expect(browser.cookie(SESSION_COOKIE)).toBeUndefined();

    const verify = await browser.post("/api/auth/email-otp/verify-email", {
      email,
      otp: dev.mail.code(email),
    });
    expect(verify.status).toBe(200);
    expect(browser.cookie(SESSION_COOKIE)).toBeTruthy();
    const current = await sessionOf(browser);
    expect((current?.user as { emailVerified: boolean } | undefined)?.emailVerified).toBe(true);

    expect((await browser.post("/api/auth/sign-out")).status).toBe(200);
    expect(browser.cookie(SESSION_COOKIE)).toBeUndefined();
    expect(await sessionOf(browser)).toBeNull();

    const wrong = await signIn(dev, email, "not-the-password-1");
    expect(wrong.response.status).toBe(401);

    const { browser: again, response } = await signIn(dev, email, TEST_PASSWORD);
    expect(response.status).toBe(200);
    const cookies = response.headers.getSetCookie();
    const session = cookies.find((line) => line.startsWith(`${SESSION_COOKIE}=`)) ?? "";
    expect(session).toMatch(/Max-Age=604800/);
    expect(session).toMatch(/HttpOnly/);
    expect(session).toMatch(/SameSite=Lax/);
    expect(session).not.toMatch(/Secure/);
    const cache = cookies.find((line) => line.startsWith("better-auth.session_data=")) ?? "";
    expect(cache).toMatch(/Max-Age=60/);

    const token = await storedToken(cluster.sql, email);
    expect(verifySessionCookie(again.cookieHeader, TEST_SECRET, false)).toBe(token);
    expect(verifySessionCookie(again.cookieHeader, `${TEST_SECRET}x`, false)).toBeNull();
    expect(verifySessionCookie(again.cookieHeader, TEST_SECRET, true)).toBeNull();

    await again.post("/api/auth/sign-out");
    const rows = await cluster.sql`select 1 from session where token = ${token}`;
    expect(rows).toHaveLength(0);
  });

  it("sets the __Secure- cookie in production, signed the way the Rust reader checks it", async () => {
    const { browser, email, password } = await signUpAndVerify(prod);
    await browser.post("/api/auth/sign-out");
    const { browser: again, response } = await signIn(prod, email, password);
    expect(response.status).toBe(200);

    const line =
      response.headers.getSetCookie().find((cookie) => cookie.startsWith(SECURE_SESSION_COOKIE)) ??
      "";
    expect(line).toMatch(/; Secure/);
    expect(again.cookie(SESSION_COOKIE)).toBeUndefined();
    const token = await storedToken(cluster.sql, email);
    expect(verifySessionCookie(again.cookieHeader, TEST_SECRET, true)).toBe(token);
    expect(verifySessionCookie(again.cookieHeader, TEST_SECRET, false)).toBeNull();
  });

  it("keeps the session row the Rust API reads, with the address the request came from", async () => {
    const { browser, email } = await signUpAndVerify(dev);
    const [row] = await cluster.sql<{ ip_address: string; expires_at: Date; created_at: Date }[]>`
      select s.ip_address, s.expires_at, s.created_at from session s join "user" u on u.id = s.user_id
       where u.email = ${email}`;
    expect(row?.ip_address).toBe(browser.address);
    const days = ((row?.expires_at.getTime() ?? 0) - (row?.created_at.getTime() ?? 0)) / 86_400_000;
    expect(Math.round(days)).toBe(7);
    expect(((await jsonOf(await browser.get("/api/auth/ok"))) as { ok: boolean }).ok).toBe(true);
  });
});
