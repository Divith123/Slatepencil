import { afterAll, beforeAll, describe, expect, it } from "vitest";
import { spawn } from "node:child_process";
import { mkdtempSync, rmSync } from "node:fs";
import { createRequire } from "node:module";
import { createServer } from "node:net";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { createApp } from "../../src/app.js";
import { silentLogger } from "../../src/log.js";
import { startServer } from "../../src/server.js";
import { CapturingMailer, TEST_PASSWORD, TEST_SECRET, testConfig } from "../support/harness.js";
import { freePort } from "../support/ports.js";
import { startCluster, type Cluster } from "../support/postgres.js";
import { until } from "../support/wait.js";

const MAIN = fileURLToPath(new URL("../../src/main.ts", import.meta.url));
// The subprocess runs from a temporary working directory, so pass the loader's full URL.
const require = createRequire(import.meta.url);
const TSX = pathToFileURL(require.resolve("tsx")).href;
const WEB = "http://localhost:3000";

let cluster: Cluster;
let workdir: string;

beforeAll(async () => {
  cluster = await startCluster();
  workdir = mkdtempSync(join(tmpdir(), "sp-auth-cwd-"));
}, 120_000);

afterAll(async () => {
  await cluster?.stop();
  rmSync(workdir, { recursive: true, force: true });
}, 60_000);

/** Cookies from `Set-Cookie` lines, as a `Cookie` header. */
function cookiesOf(response: Response): string {
  return response.headers
    .getSetCookie()
    .map((line) => line.split(";")[0] ?? "")
    .join("; ");
}

async function over(base: string, path: string, body: unknown, cookie = "", headers = {}) {
  return fetch(`${base}${path}`, {
    method: "POST",
    headers: {
      "content-type": "application/json",
      origin: WEB,
      ...(cookie ? { cookie } : {}),
      ...headers,
    },
    body: JSON.stringify(body),
  });
}

async function signedUp(base: string, mail: CapturingMailer, email: string, headers = {}) {
  expect(
    (
      await over(
        base,
        "/api/auth/sign-up/email",
        { name: "Asha Rao", email, password: TEST_PASSWORD },
        "",
        headers,
      )
    ).status,
  ).toBe(200);
  const verified = await over(
    base,
    "/api/auth/email-otp/verify-email",
    { email, otp: mail.code(email) },
    "",
    headers,
  );
  expect(verified.status).toBe(200);
  return cookiesOf(verified);
}

async function serving(trustedProxies: string[]) {
  const mail = new CapturingMailer();
  const app = createApp(testConfig(cluster.url, { trustedProxies }), {
    mailer: mail,
    logger: silentLogger,
  });
  const server = await startServer(app, { port: 0, host: "127.0.0.1" }, silentLogger);
  return {
    mail,
    base: `http://127.0.0.1:${server.port}`,
    stop: async () => {
      await server.stop();
      await app.close();
    },
  };
}

describe("the HTTP server in front of the handler", () => {
  it("signs a person in over a real socket, and names the socket's address, not the header's", async () => {
    const { mail, base, stop } = await serving([]);
    try {
      const email = `socket-${process.pid}@example.test`;
      const cookie = await signedUp(base, mail, email, { "x-forwarded-for": "203.0.113.9" });
      expect(cookie).toContain("better-auth.session_token=");

      const session = await fetch(`${base}/api/auth/get-session`, {
        headers: { cookie, origin: WEB },
      });
      expect(session.status).toBe(200);
      expect(session.headers.get("x-request-id")).toMatch(/^[0-9a-f-]{36}$/);
      expect(session.headers.get("x-content-type-options")).toBe("nosniff");
      expect(session.headers.get("access-control-allow-origin")).toBe(WEB);

      const [row] = await cluster.sql<{ ip_address: string }[]>`
        select s.ip_address from session s join "user" u on u.id = s.user_id where u.email = ${email}`;
      expect(row?.ip_address).toBe("127.0.0.1");
      expect((await fetch(`${base}/health`)).status).toBe(200);
      expect((await fetch(`${base}/ready`)).status).toBe(200);
    } finally {
      await stop();
    }
  });

  it("believes the forwarded address only from a listed proxy", async () => {
    const { mail, base, stop } = await serving(["127.0.0.1"]);
    try {
      const email = `proxied-${process.pid}@example.test`;
      await signedUp(base, mail, email, { "x-forwarded-for": "203.0.113.9" });
      const [row] = await cluster.sql<{ ip_address: string }[]>`
        select s.ip_address from session s join "user" u on u.id = s.user_id where u.email = ${email}`;
      expect(row?.ip_address).toBe("203.0.113.9");
    } finally {
      await stop();
    }
  });
});

interface Child {
  stderr(): string;
  stdout(): string;
  exited: Promise<number | null>;
  kill(signal: NodeJS.Signals): void;
}

function run(env: Record<string, string>): Child {
  const child = spawn(process.execPath, ["--import", TSX, MAIN], {
    cwd: workdir,
    env: { PATH: process.env.PATH ?? "", HOME: process.env.HOME ?? "", ...env },
    stdio: ["ignore", "pipe", "pipe"],
  });
  let out = "";
  let err = "";
  child.stdout.on("data", (chunk: Buffer) => (out += chunk.toString()));
  child.stderr.on("data", (chunk: Buffer) => (err += chunk.toString()));
  const exited = new Promise<number | null>((resolve) =>
    child.once("exit", (code) => resolve(code)),
  );
  return { stderr: () => err, stdout: () => out, exited, kill: (signal) => child.kill(signal) };
}

const environment = (port: number, databaseUrl: string): Record<string, string> => ({
  NODE_ENV: "test",
  HOST: "127.0.0.1",
  PORT: String(port),
  DATABASE_URL: databaseUrl,
  BETTER_AUTH_SECRET: TEST_SECRET,
  BETTER_AUTH_URL: `http://127.0.0.1:${port}`,
  WEB_URL: WEB,
});

describe("the process", () => {
  it("starts, answers, and shuts down on SIGTERM with a clean exit", async () => {
    const port = await freePort();
    const child = run(environment(port, cluster.url));
    try {
      const base = `http://127.0.0.1:${port}`;
      await until(async () => (await fetch(`${base}/health`)).ok, "/health");
      expect((await fetch(`${base}/ready`)).status).toBe(200);
      expect((await (await fetch(`${base}/api/auth/ok`)).json()) as unknown).toEqual({ ok: true });
      expect((await fetch(`${base}/api/meta/auth`)).status).toBe(200);
    } finally {
      child.kill("SIGTERM");
    }
    expect(await child.exited).toBe(0);
    expect(child.stderr()).toContain("shutting down");
    for (const secret of [TEST_SECRET, new URL(cluster.url).password]) {
      expect(child.stderr()).not.toContain(secret);
      expect(child.stdout()).not.toContain(secret);
    }
  });

  it("stays up and says it is not ready while the database does not answer", async () => {
    const port = await freePort();
    const dead = new URL(cluster.url);
    dead.port = String(await freePort());
    const child = run(environment(port, dead.toString()));
    try {
      const base = `http://127.0.0.1:${port}`;
      await until(async () => (await fetch(`${base}/health`)).ok, "/health");
      expect((await fetch(`${base}/ready`)).status).toBe(503);
    } finally {
      child.kill("SIGINT");
    }
    expect(await child.exited).toBe(0);
    expect(child.stderr()).toContain("database is not answering");
    expect(child.stderr()).not.toContain(new URL(cluster.url).password);
  });

  it("refuses to start without a secret, naming the variable and nothing else", async () => {
    const port = await freePort();
    const { BETTER_AUTH_SECRET: _secret, ...without } = environment(port, cluster.url);
    const child = run(without);
    expect(await child.exited).toBe(1);
    expect(child.stderr()).toBe(
      "auth-host cannot start. ConfigError: BETTER_AUTH_SECRET is not set. Copy .env.example to .env at the repository root and fill it in.\n",
    );
  });

  it("refuses a short secret without printing it", async () => {
    const port = await freePort();
    const child = run({
      ...environment(port, cluster.url),
      BETTER_AUTH_SECRET: "short-synthetic-secret",
    });
    expect(await child.exited).toBe(1);
    expect(child.stderr()).toContain("BETTER_AUTH_SECRET must be at least 32 characters");
    expect(child.stderr()).not.toContain("short-synthetic-secret");
  });

  it("refuses to start when the port is taken", async () => {
    const taken = createServer();
    await new Promise<void>((resolve) => taken.listen(0, "127.0.0.1", resolve));
    const address = taken.address();
    const port = typeof address === "object" && address ? address.port : 0;
    try {
      const child = run(environment(port, cluster.url));
      expect(await child.exited).toBe(1);
      expect(child.stderr()).toContain("auth-host cannot start. Error: listen EADDRINUSE");
      expect(child.stderr()).not.toContain(TEST_SECRET);
    } finally {
      taken.close();
    }
  });
});
