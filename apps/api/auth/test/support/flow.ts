import type { Sql } from "postgres";
import { jsonOf, TEST_PASSWORD, type Booted, type Browser } from "./harness.js";

let accounts = 0;

/** An address no other account in this process has used. */
export function freshEmail(label = "person"): string {
  return `${label}-${process.pid}-${accounts++}@example.test`;
}

/** Signs up, enters the mailed code, and returns the browser, signed in by the verification. */
export async function signUpAndVerify(
  system: Booted,
  options: { email?: string; password?: string; name?: string } = {},
): Promise<{ browser: Browser; email: string; password: string }> {
  const email = options.email ?? freshEmail();
  const password = options.password ?? TEST_PASSWORD;
  const browser = system.browser();

  const signUp = await browser.post("/api/auth/sign-up/email", {
    name: options.name ?? "Asha Rao",
    email,
    password,
  });
  if (signUp.status !== 200) throw new Error(`sign-up answered ${signUp.status}`);

  const verify = await browser.post("/api/auth/email-otp/verify-email", {
    email,
    otp: system.mail.code(email),
  });
  if (verify.status !== 200) throw new Error(`verification answered ${verify.status}`);
  return { browser, email, password };
}

/** A new browser that signs in with a password. */
export async function signIn(
  system: Booted,
  email: string,
  password: string,
): Promise<{ browser: Browser; response: Response }> {
  const browser = system.browser();
  const response = await browser.post("/api/auth/sign-in/email", { email, password });
  return { browser, response };
}

/** What the library says about the browser's session. */
export async function sessionOf(browser: Browser): Promise<Record<string, unknown> | null> {
  const body = await jsonOf(await browser.get("/api/auth/get-session"));
  return body.session ? body : null;
}

/** The token stored for a person's newest session, which is what the Rust API looks up. */
export async function storedToken(sql: Sql, email: string): Promise<string> {
  const [row] = await sql<{ token: string }[]>`
    select s.token from session s join "user" u on u.id = s.user_id
     where u.email = ${email} order by s.created_at desc limit 1`;
  if (!row) throw new Error(`no session is stored for ${email}`);
  return row.token;
}

/** The id better-auth gave a person. */
export async function userIdOf(sql: Sql, email: string): Promise<string> {
  const [row] = await sql<{ id: string }[]>`select id from "user" where email = ${email}`;
  if (!row) throw new Error(`there is no account for ${email}`);
  return row.id;
}
