import { afterAll, beforeAll, describe, expect, it } from "vitest";
import { SESSION_COOKIE } from "../support/cookie.js";
import { freshEmail, signIn, signUpAndVerify, userIdOf } from "../support/flow.js";
import { boot, jsonOf, TEST_PASSWORD, testConfig, type Booted } from "../support/harness.js";
import { startCluster, type Cluster } from "../support/postgres.js";
import { inOrder } from "../support/wait.js";
import { secretOfTotpUri, totpCode } from "../support/totp.js";

let cluster: Cluster;
let system: Booted;

beforeAll(async () => {
  cluster = await startCluster();
  system = boot(testConfig(cluster.url));
}, 120_000);

afterAll(async () => {
  await system?.close();
  await cluster?.stop();
}, 60_000);

describe("resetting a password", () => {
  it("mails a link that lands on the web app, then signs every device out", async () => {
    const { browser, email } = await signUpAndVerify(system);
    const stranger = system.browser();

    const asked = await stranger.post("/api/auth/request-password-reset", {
      email,
      redirectTo: "/reset-password",
    });
    expect(asked.status).toBe(200);
    const mail = system.mail.to(email).at(-1);
    expect(mail?.subject).toBe("Reset your Slatepencil password");

    const link = new URL(system.mail.link(email));
    expect(link.origin).toBe("http://localhost:4001");
    expect(link.searchParams.get("callbackURL")).toBe("http://localhost:3000/reset-password");

    const clicked = await stranger.send("GET", `${link.pathname}${link.search}`);
    expect(clicked.status).toBe(302);
    const landing = new URL(clicked.headers.get("location") ?? "");
    expect(`${landing.origin}${landing.pathname}`).toBe("http://localhost:3000/reset-password");
    const token = landing.searchParams.get("token");
    expect(token).toBeTruthy();

    const newPassword = "another-horse-battery-7";
    const changed = await stranger.post("/api/auth/reset-password", { newPassword, token });
    expect(changed.status).toBe(200);

    const gone = await jsonOf(await browser.get("/api/auth/get-session?disableCookieCache=true"));
    expect(gone.session).toBeUndefined();
    expect(
      await cluster.sql`select 1 from session s join "user" u on u.id = s.user_id where u.email = ${email}`,
    ).toHaveLength(0);
    expect((await signIn(system, email, TEST_PASSWORD)).response.status).toBe(401);
    expect((await signIn(system, email, newPassword)).response.status).toBe(200);
  });

  it("keeps the token out of the database in the clear and refuses it a second time", async () => {
    const { email } = await signUpAndVerify(system);
    const stranger = system.browser();
    await stranger.post("/api/auth/request-password-reset", {
      email,
      redirectTo: "/reset-password",
    });
    const token = new URL(system.mail.link(email)).pathname.split("/").at(-1) ?? "";
    expect(token).not.toBe("");

    const stored =
      await cluster.sql`select identifier from verification where identifier like ${`%${token}%`}`;
    expect(stored).toHaveLength(0);

    const body = { newPassword: "yet-another-password-3", token };
    expect((await stranger.post("/api/auth/reset-password", body)).status).toBe(200);
    expect((await stranger.post("/api/auth/reset-password", body)).status).toBe(400);
  });

  it("closes the by-code routes the product never offers", async () => {
    const anon = system.browser();
    const closed = [
      "/api/auth/email-otp/request-password-reset",
      "/api/auth/email-otp/reset-password",
      "/api/auth/forget-password/email-otp",
    ];
    const answers = await inOrder(closed, (path) => anon.post(path, { email: "a@example.test" }));
    expect(answers.map((answer) => answer.status)).toEqual([404, 404, 404]);
  });
});

describe("the profile", () => {
  it("accepts a name and a theme, and refuses what the guard refuses", async () => {
    const { browser, email } = await signUpAndVerify(system);

    const ok = await browser.post("/api/auth/update-user", {
      name: "  New   Name ",
      theme: "dark",
    });
    expect(ok.status).toBe(200);
    const [row] = await cluster.sql<
      { name: string; theme: string }[]
    >`select name, theme from "user" where email = ${email}`;
    expect(row?.theme).toBe("dark");

    const refusals = await inOrder(
      [{ image: "https://evil.example/x.png" }, { name: "" }, { name: "###" }, { theme: "neon" }],
      (body) => browser.post("/api/auth/update-user", body),
    );
    expect(refusals.map((refused) => refused.status)).toEqual([400, 400, 400, 400]);
    const codes = await Promise.all(refusals.map(async (refused) => (await jsonOf(refused)).code));
    expect(codes).toEqual(Array(4).fill("INVALID_PROFILE_UPDATE"));
  });

  it("takes a picture only from the person's own folder", async () => {
    const { browser, email } = await signUpAndVerify(system);
    const id = await userIdOf(cluster.sql, email);
    const own = `https://files.example.test/workspace-assets/users/${id}/avatar/6f1c-aa.png`;
    expect((await browser.post("/api/auth/update-user", { image: own })).status).toBe(200);
    const theirs = `https://files.example.test/workspace-assets/users/someone-else/avatar/6f1c-aa.png`;
    expect((await browser.post("/api/auth/update-user", { image: theirs })).status).toBe(400);
  });
});

describe("closing an account", () => {
  it("is refused while the account founded an institution, then allowed", async () => {
    const { browser, email } = await signUpAndVerify(system);
    const userId = await userIdOf(cluster.sql, email);
    await cluster.sql`insert into workspace (id, user_id, name) values (${`w-${userId}`}, ${userId}, 'Oak Coaching')`;

    const refused = await browser.post("/api/auth/delete-user", { password: TEST_PASSWORD });
    expect(refused.status).toBe(403);
    const body = await jsonOf(refused);
    expect(body.code).toBe("ACCOUNT_FOUNDS_INSTITUTION");
    expect(body.message).toMatch(/founded Oak Coaching/);
    expect(await cluster.sql`select 1 from "user" where email = ${email}`).toHaveLength(1);

    await cluster.sql`delete from workspace where user_id = ${userId}`;
    expect((await browser.post("/api/auth/delete-user", { password: TEST_PASSWORD })).status).toBe(
      200,
    );
    expect(await cluster.sql`select 1 from "user" where email = ${email}`).toHaveLength(0);
  });
});

describe("changing the email address", () => {
  it("mails a code to the new address for staff", async () => {
    const { browser, email } = await signUpAndVerify(system);
    const newEmail = `new-${email}`;
    const asked = await browser.post("/api/auth/email-otp/request-email-change", { newEmail });
    expect(asked.status).toBe(200);
    expect(system.mail.to(newEmail).at(-1)?.subject).toMatch(/^Your new email code: \d{6}$/);

    const changed = await browser.post("/api/auth/email-otp/change-email", {
      newEmail,
      otp: system.mail.code(newEmail),
    });
    expect(changed.status).toBe(200);
    expect(await cluster.sql`select 1 from "user" where email = ${newEmail}`).toHaveLength(1);
  });

  it("is refused for a parent, who is known to the school by that address", async () => {
    const { browser, email } = await signUpAndVerify(system);
    const userId = await userIdOf(cluster.sql, email);
    const founder = freshEmail("founder");
    await cluster.sql`insert into "user" (id, name, email) values (${founder}, 'Founder', ${founder})`;
    await cluster.sql`insert into workspace (id, user_id, name) values (${`w-${founder}`}, ${founder}, 'Oak Coaching')`;
    await cluster.sql`insert into workspace_member (id, workspace_id, user_id, role) values (${`m-${founder}`}, ${`w-${founder}`}, ${userId}, 'guardian')`;

    const refusals = await inOrder(
      ["/api/auth/email-otp/request-email-change", "/api/auth/email-otp/change-email"],
      (path) => browser.post(path, { newEmail: `parent-${email}`, otp: "123456" }),
    );
    expect(refusals.map((refused) => refused.status)).toEqual([403, 403]);
    const codes = await Promise.all(refusals.map(async (refused) => (await jsonOf(refused)).code));
    expect(codes).toEqual(["PARENT_EMAIL_FIXED", "PARENT_EMAIL_FIXED"]);
    expect(system.mail.to(`parent-${email}`)).toHaveLength(0);
  });
});

describe("two-step verification", () => {
  it("turns on with a code from an authenticator, then asks for one at sign-in", async () => {
    const { browser, email, password } = await signUpAndVerify(system);

    const enabled = await jsonOf(
      await browser.post("/api/auth/two-factor/enable", { method: "totp", password }),
    );
    const secret = secretOfTotpUri(String(enabled.totpURI));
    expect(secret).not.toBe("");
    expect(enabled.backupCodes).toHaveLength(10);

    const verified = await browser.post("/api/auth/two-factor/verify-totp", {
      code: await totpCode(secret),
    });
    expect(verified.status).toBe(200);
    const [flag] = await cluster.sql<
      { two_factor_enabled: boolean }[]
    >`select two_factor_enabled from "user" where email = ${email}`;
    expect(flag?.two_factor_enabled).toBe(true);
    await browser.post("/api/auth/sign-out");

    const { browser: again, response } = await signIn(system, email, password);
    expect(response.status).toBe(200);
    expect((await jsonOf(response)).twoFactorRedirect).toBe(true);
    expect(again.cookie(SESSION_COOKIE)).toBeUndefined();
    expect(again.cookie("better-auth.two_factor")).toBeTruthy();

    const wrong = await again.post("/api/auth/two-factor/verify-totp", { code: "000000" });
    expect(wrong.status).toBe(401);
    const second = await again.post("/api/auth/two-factor/verify-totp", {
      code: await totpCode(secret),
    });
    expect(second.status).toBe(200);
    expect(again.cookie(SESSION_COOKIE)).toBeTruthy();
  });

  it("keeps the secret and the backup codes unreadable in the database", async () => {
    const { browser, email, password } = await signUpAndVerify(system);
    const enabled = await jsonOf(
      await browser.post("/api/auth/two-factor/enable", { method: "totp", password }),
    );
    const secret = secretOfTotpUri(String(enabled.totpURI));
    const [row] = await cluster.sql<{ secret: string; backup_codes: string }[]>`
      select t.secret, t.backup_codes from two_factor t join "user" u on u.id = t.user_id where u.email = ${email}`;
    expect(row?.secret).not.toContain(secret);
    const first = (enabled.backupCodes as string[])[0] ?? "";
    expect(row?.backup_codes).not.toContain(first);
  });
});
