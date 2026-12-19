/**
 * The session cookie `apps/api/auth` really issues, for the Rust API to read.
 *
 * A throw-away PostgreSQL server gets the legacy baseline schema; `apps/api/auth` is booted on it and a
 * person signs up, enters the mailed code and signs in, once as in development (`better-auth.session_token`)
 * and once as in production (`__Secure-better-auth.session_token`). The `Cookie` header a browser
 * would send, the secret that signed it and the session token stored in the database are written to
 * `parity/fixtures/auth_cookie.json`; `crates/authz/tests/parity_auth_cookie.rs` must read the same
 * token back from the same header.
 *
 *   tsx parity/gen/auth-cookie.ts
 *
 * Needs PostgreSQL 18 (`SLATEPENCIL_PG_BIN`, default /opt/homebrew/opt/postgresql@18/bin). Nothing
 * is sent and nothing outside a temporary directory is touched.
 */
import { mkdirSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { verifySessionCookie } from "../../auth/test/support/cookie.ts";
import { signIn, signUpAndVerify, storedToken } from "../../auth/test/support/flow.ts";
import { boot, TEST_SECRET, testConfig } from "../../auth/test/support/harness.ts";
import { startCluster, type Cluster } from "../../auth/test/support/postgres.ts";
import { inOrder } from "../../auth/test/support/wait.ts";

interface Case {
  seed: number;
  input: { cookie: string; secret: string; secure: boolean; mode: string };
  output: string | null;
}

type Issued = Omit<Case, "seed">;

/** Signs a person up, verifies them and signs them in on `apps/api/auth` in one mode, and records what came out. */
async function issue(cluster: Cluster, isProd: boolean): Promise<Issued[]> {
  const system = boot(testConfig(cluster.url, { isProd }));
  try {
    const where = isProd ? "production" : "development";
    const { browser, email, password } = await signUpAndVerify(system);
    const afterVerifying = browser.cookieHeader;
    const first = await storedToken(cluster.sql, email);

    await browser.post("/api/auth/sign-out");
    const again = await signIn(system, email, password);
    if (again.response.status !== 200) throw new Error("sign-in was refused");
    const token = await storedToken(cluster.sql, email);
    const cookie = again.browser.cookieHeader;

    const input = (mode: string, over: Partial<Case["input"]> = {}): Case["input"] => ({
      cookie,
      secret: TEST_SECRET,
      secure: isProd,
      mode: `${where}, ${mode}`,
      ...over,
    });
    return [
      { input: input("after verifying", { cookie: afterVerifying }), output: first },
      { input: input("after signing in"), output: token },
      // The same cookies must be refused by anything that is not the issuing secret and prefix.
      { input: input("wrong secret", { secret: `${TEST_SECRET}-other` }), output: null },
      { input: input("other prefix", { secure: !isProd }), output: null },
      {
        input: input("altered token", { cookie: cookie.replace(token, `${token.slice(0, -1)}x`) }),
        output: null,
      },
    ];
  } finally {
    await system.close();
  }
}

const cluster = await startCluster();
let issued: Issued[];
try {
  issued = (await inOrder([false, true], (isProd) => issue(cluster, isProd))).flat();
} finally {
  await cluster.stop();
}
const cases: Case[] = issued.map(({ input, output }, index) => ({
  seed: index + 1,
  input,
  output,
}));

for (const { input, output } of cases) {
  const got = verifySessionCookie(input.cookie, input.secret, input.secure);
  if (got !== output) {
    throw new Error(`"${input.mode}": the TypeScript check read ${got}, not ${output}`);
  }
}

const dir = resolve(import.meta.dirname, "../fixtures");
mkdirSync(dir, { recursive: true });
writeFileSync(
  resolve(dir, "auth_cookie.json"),
  `${JSON.stringify({ module: "auth_cookie", legacy: "apps/api/auth (better-auth on a throw-away PostgreSQL)", cases })}\n`,
);
console.log(
  `parity: wrote auth_cookie.json (${cases.length} cases, ${cases.filter((c) => c.output !== null).length} accepted)`,
);
