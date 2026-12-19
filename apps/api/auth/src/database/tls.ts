import { readFileSync } from "node:fs";

/**
 * The chain is always verified (verify-full), so each host needs its own pinned root CA rather than
 * one provider's CA applied to everything. A host that is not listed is expected to use a publicly
 * trusted CA, so verification falls back to the system trust store. Verification stays on in every
 * branch: an unrelated CA is rejected, never accepted.
 *
 * The same table, files and rules as the Rust API, so one environment file reaches the same database
 * and cache from either process.
 */
const PINNED_ROOT_CAS: ReadonlyArray<{ hostSuffix: string; file: string | null }> = [
  { hostSuffix: ".supabase.com", file: "supabase-root-ca.pem" },
  // Aiven's Valkey answers with a publicly trusted certificate, not the project CA, so it is
  // verified against the system trust store. Listed before the rule for the rest of Aiven.
  { hostSuffix: ".a.aivencloud.com", file: null },
  { hostSuffix: ".aivencloud.com", file: "aiven-root-ca.pem" },
  // BYONEDOT's private Oracle services: Postgres and Valkey are never public, so their certificates
  // come from our own CA. A developer laptop reaches them as `localhost` through the bastion tunnel.
  { hostSuffix: "localhost", file: "byonedot-private-ca.pem" },
  { hostSuffix: "byonedot-postgres", file: "byonedot-private-ca.pem" },
  { hostSuffix: "byonedot-valkey", file: "byonedot-private-ca.pem" },
  { hostSuffix: "db.byonedot.in", file: "byonedot-private-ca.pem" },
  { hostSuffix: "valkey.byonedot.in", file: "byonedot-private-ca.pem" },
  { hostSuffix: "140.245.195.243", file: "byonedot-private-ca.pem" },
  { hostSuffix: "140.245.246.246", file: "byonedot-private-ca.pem" },
];

type Tls = { ca?: string; rejectUnauthorized: true };

function hostOf(url: string): string {
  return URL.parse(url)?.hostname ?? "";
}

function pinnedCa(host: string): string | undefined {
  const pinned = PINNED_ROOT_CAS.find((entry) => host.endsWith(entry.hostSuffix));
  if (!pinned?.file) return undefined;
  return readFileSync(new URL(`../../certs/${pinned.file}`, import.meta.url), "utf8");
}

function caFrom(file: string): string {
  return readFileSync(file, "utf8");
}

function tlsFor(databaseUrl: string, caFile: string | undefined): Tls {
  const ca = caFile ? caFrom(caFile) : pinnedCa(hostOf(databaseUrl));
  return ca ? { ca, rejectUnauthorized: true } : { rejectUnauthorized: true };
}

/**
 * The `ssl` setting for a Postgres connection: `tlsFor`, with one exception, a throwaway test
 * database on this machine, which has no certificate. It needs all four of: NODE_ENV=test, an
 * explicit `sslmode=disable`, a loopback host, and a database named slatepencil_test* or
 * slatepencil_e2e*. A production process can never reach the exception.
 *
 * `caFile` is the PEM of the authority that signed the server's certificate, for a database whose
 * certificate none of the pinned authorities issued (`DATABASE_CA_FILE`). It replaces the pinned
 * lookup for that connection and verification stays on.
 */
export function sslFor(databaseUrl: string, nodeEnv: string, caFile?: string): Tls | false {
  if (nodeEnv === "test") {
    const url = URL.parse(databaseUrl);
    if (url) {
      const loopback = ["127.0.0.1", "localhost", "[::1]"].includes(url.hostname);
      const testDatabase = /^slatepencil_(test|e2e)[a-z0-9_]*$/.test(
        url.pathname.replace(/^\//, ""),
      );
      if (loopback && testDatabase && url.searchParams.get("sslmode") === "disable") return false;
    }
  }
  return tlsFor(databaseUrl, caFile);
}

/**
 * TLS options for a `rediss://` URL whose host uses one of the pinned CAs. Any other Redis address
 * returns undefined, so ioredis keeps its default (system trust store, verification on).
 */
export function redisTlsFor(
  redisUrl: string,
): { ca: string; rejectUnauthorized: true } | undefined {
  if (URL.parse(redisUrl)?.protocol !== "rediss:") return undefined;
  const ca = pinnedCa(hostOf(redisUrl));
  return ca ? { ca, rejectUnauthorized: true } : undefined;
}
