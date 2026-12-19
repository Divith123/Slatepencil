import { execFileSync, spawnSync } from "node:child_process";
import { randomBytes } from "node:crypto";
import { appendFileSync, existsSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import postgres, { type Sql } from "postgres";
import { freePort } from "./ports.js";

const DEFAULT_BIN = "/opt/homebrew/opt/postgresql@18/bin";
const BASELINE = fileURLToPath(
  new URL("../../../crates/persistence/migrations/0001_legacy_baseline.sql", import.meta.url),
);

/** A name `database/tls.ts` accepts for an unencrypted loopback connection when NODE_ENV=test. */
const DATABASE = "slatepencil_test_auth";

export interface Cluster {
  /** The connection string of the empty-but-for-the-baseline database. */
  readonly url: string;
  /** A connection for assertions and fixtures, closed by {@link Cluster.stop}. */
  readonly sql: Sql;
  /** Stops the server and removes its directory. Safe to call twice. */
  stop(): Promise<void>;
}

function binary(name: string): string {
  const dir = process.env.SLATEPENCIL_PG_BIN ?? DEFAULT_BIN;
  const path = join(dir, name);
  if (!existsSync(path)) {
    throw new Error(
      `${path} does not exist. Install PostgreSQL 18 or point SLATEPENCIL_PG_BIN at its bin directory.`,
    );
  }
  return path;
}

const running = new Set<{ stopNow(): void }>();
let hooked = false;

function stopAll(): void {
  for (const cluster of running) cluster.stopNow();
}

/** A server this process started must not outlive it, however the process ends. */
function ensureCleanupOnExit(): void {
  if (hooked) return;
  hooked = true;
  process.on("exit", stopAll);
  for (const [signal, code] of [
    ["SIGINT", 130],
    ["SIGTERM", 143],
    ["SIGHUP", 129],
  ] as const) {
    process.on(signal, () => {
      stopAll();
      process.exit(code);
    });
  }
}

/**
 * A throw-away PostgreSQL server for one test file: a fresh data directory under the system temp
 * directory, listening on 127.0.0.1 only, on a free port, behind a password made for this run, with
 * the legacy baseline schema applied. Nothing outside that directory is read or written.
 */
export async function startCluster(): Promise<Cluster> {
  const initdb = binary("initdb");
  const pgCtl = binary("pg_ctl");
  const psql = binary("psql");

  const root = mkdtempSync(join(tmpdir(), "sp-auth-pg-"));
  const data = join(root, "data");
  const password = randomBytes(18).toString("base64url");
  const port = await freePort();
  let started = false;

  const stopNow = () => {
    if (started) {
      spawnSync(pgCtl, ["-D", data, "-m", "immediate", "-w", "-t", "30", "stop"], {
        stdio: "ignore",
      });
      started = false;
    }
    rmSync(root, { recursive: true, force: true });
    running.delete(handle);
  };
  const handle = { stopNow };
  running.add(handle);
  ensureCleanupOnExit();

  let sql: Sql | undefined;
  try {
    writeFileSync(join(root, "password"), password, { mode: 0o600 });
    execFileSync(
      initdb,
      [
        "-D",
        data,
        "-U",
        "postgres",
        "-A",
        "scram-sha-256",
        `--pwfile=${join(root, "password")}`,
        "-E",
        "UTF8",
        "--locale=C",
        "--no-sync",
      ],
      { stdio: "pipe" },
    );
    appendFileSync(
      join(data, "postgresql.conf"),
      [
        "listen_addresses = '127.0.0.1'",
        `port = ${port}`,
        "unix_socket_directories = ''",
        "fsync = off",
        "synchronous_commit = off",
        "full_page_writes = off",
        "shared_buffers = 32MB",
        "max_connections = 60",
        "",
      ].join("\n"),
    );
    execFileSync(pgCtl, ["-D", data, "-l", join(root, "postgres.log"), "-w", "-t", "60", "start"], {
      stdio: "pipe",
    });
    started = true;

    const env = { ...process.env, PGPASSWORD: password };
    const run = (database: string, args: string[]) =>
      execFileSync(
        psql,
        [
          "-h",
          "127.0.0.1",
          "-p",
          String(port),
          "-U",
          "postgres",
          "-d",
          database,
          "-X",
          "-q",
          "-v",
          "ON_ERROR_STOP=1",
          ...args,
        ],
        { env, stdio: "pipe" },
      );
    run("postgres", ["-c", `create database ${DATABASE}`]);
    run(DATABASE, ["-f", BASELINE]);

    const url = `postgres://postgres:${password}@127.0.0.1:${port}/${DATABASE}?sslmode=disable`;
    const connection = postgres(url, { max: 2, ssl: false, onnotice: () => {} });
    sql = connection;
    return {
      url,
      sql: connection,
      async stop() {
        await connection.end({ timeout: 5 }).catch(() => undefined);
        stopNow();
      },
    };
  } catch (error) {
    await sql?.end({ timeout: 1 }).catch(() => undefined);
    stopNow();
    throw error;
  }
}
