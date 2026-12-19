import { drizzle } from "drizzle-orm/postgres-js";
import postgres from "postgres";
import type { AuthConfig } from "../config.js";
import * as schema from "./schema.js";
import { sslFor } from "./tls.js";

/**
 * Supabase's transaction-mode pooler (6543) hands the same connection to different clients, so a
 * named prepared statement can vanish mid-session. Disable them there; direct connections keep them.
 */
const isTransactionPooler = (url: string): boolean => URL.parse(url)?.port === "6543";

/**
 * One pool, used both by better-auth (through Drizzle) and by the guards (plain SQL). Idle
 * connections are handed back after 30 seconds so a quiet instance does not hold seats the
 * database's connection limit needs for a busy one; connecting gives up after 10 seconds so a
 * request fails while its caller is still waiting.
 */
export function createDatabase(
  config: Pick<AuthConfig, "databaseUrl" | "databaseCaFile" | "databasePoolMax" | "nodeEnv">,
) {
  const sql = postgres(config.databaseUrl, {
    max: config.databasePoolMax,
    idle_timeout: 30,
    connect_timeout: 10,
    prepare: !isTransactionPooler(config.databaseUrl),
    ssl: sslFor(config.databaseUrl, config.nodeEnv, config.databaseCaFile),
  });
  return { sql, db: drizzle(sql, { schema }) };
}

export type Database = ReturnType<typeof createDatabase>["db"];
