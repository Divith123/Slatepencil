import { describe, expect, it } from "vitest";
import { mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

import { redisTlsFor, sslFor } from "../src/database/tls.js";

const CA = "-----BEGIN CERTIFICATE-----\nMIIBsample\n-----END CERTIFICATE-----\n";

function caFile(): string {
  const file = join(mkdtempSync(join(tmpdir(), "tls-")), "ca.pem");
  writeFileSync(file, CA);
  return file;
}

describe("the database's TLS", () => {
  it("always verifies, trusting the system store for a host with no pinned authority", () => {
    expect(sslFor("postgres://u:p@db.example.com:5432/app", "production")).toEqual({
      rejectUnauthorized: true,
    });
  });

  it("pins the authority of a host it knows", () => {
    const tls = sslFor("postgres://u:p@localhost:5433/app", "production");
    expect(tls).toMatchObject({ rejectUnauthorized: true });
    expect(tls && "ca" in tls ? tls.ca : "").toContain("BEGIN CERTIFICATE");
  });

  it("trusts the authority named by a CA file instead, and still verifies", () => {
    const tls = sslFor("postgres://u:p@localhost:5433/app", "production", caFile());
    expect(tls).toEqual({ ca: CA, rejectUnauthorized: true });
  });

  it("uses a named CA file for a host that has no pinned authority at all", () => {
    expect(sslFor("postgres://u:p@db.example.com/app", "production", caFile())).toEqual({
      ca: CA,
      rejectUnauthorized: true,
    });
  });

  it("turns TLS off only for a loopback test database that says so", () => {
    expect(sslFor("postgres://u@127.0.0.1/slatepencil_test_1?sslmode=disable", "test")).toBe(false);
    expect(
      sslFor("postgres://u@127.0.0.1/slatepencil_test_1?sslmode=disable", "production"),
    ).toEqual({
      rejectUnauthorized: true,
    });
    expect(sslFor("postgres://u@10.0.0.5/slatepencil_test_1?sslmode=disable", "test")).toEqual({
      rejectUnauthorized: true,
    });
    expect(sslFor("postgres://u@127.0.0.1/app?sslmode=disable", "test")).toEqual({
      rejectUnauthorized: true,
    });
  });

  it("gives Redis TLS options only for rediss:// URLs", () => {
    expect(redisTlsFor("redis://default:p@localhost:6380")).toBeUndefined();
    expect(redisTlsFor("rediss://default:p@cache.example.com:6379")).toBeUndefined();
    expect(redisTlsFor("rediss://default:p@localhost:6380")).toMatchObject({
      rejectUnauthorized: true,
    });
  });

  it("verifies Aiven's Valkey against the system store, and Aiven's other hosts against its CA", () => {
    expect(redisTlsFor("rediss://default:p@cache-project.a.aivencloud.com:28890")).toBeUndefined();
    expect(redisTlsFor("rediss://default:p@cache-project.b.aivencloud.com:28890")).toMatchObject({
      rejectUnauthorized: true,
    });
  });
});
