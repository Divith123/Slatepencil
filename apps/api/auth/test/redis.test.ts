import { afterAll, beforeAll, describe, expect, it } from "vitest";
import { Redis } from "ioredis";
import { buildSecondaryStorage } from "../src/cache/secondary-storage.js";
import { signIn, signUpAndVerify, storedToken } from "./support/flow.js";
import { boot, testConfig, type Booted } from "./support/harness.js";
import { freePort } from "./support/ports.js";
import { startCluster, type Cluster } from "./support/postgres.js";
import { inOrder } from "./support/wait.js";
import { findRedisServer, startRedis, type RedisServer } from "./support/redis.js";

const binary = findRedisServer();

describe.skipIf(binary === undefined)("sessions and rate limits kept in Redis", () => {
  let cluster: Cluster;
  let server: RedisServer;
  let system: Booted;
  let client: Redis;

  beforeAll(async () => {
    cluster = await startCluster();
    server = await startRedis(binary ?? "");
    client = new Redis(server.url);
    system = boot(testConfig(cluster.url, { redis: { enabled: true, url: server.url } }));
  }, 120_000);

  afterAll(async () => {
    await system?.close();
    client?.disconnect();
    await server?.stop();
    await cluster?.stop();
  }, 60_000);

  it("keeps the session in Redis as the fast path and in Postgres as the copy the Rust API reads", async () => {
    const { browser, email, password } = await signUpAndVerify(system);
    await browser.post("/api/auth/sign-out");
    const { browser: again } = await signIn(system, email, password);
    const token = await storedToken(cluster.sql, email);

    expect(await client.get(token)).toContain(token);
    expect(await client.ttl(token)).toBeGreaterThan(0);
    expect((await again.get("/api/auth/get-session")).status).toBe(200);

    await again.post("/api/auth/sign-out");
    expect(await client.get(token)).toBeNull();
    expect(await cluster.sql`select 1 from session where token = ${token}`).toHaveLength(0);
  });

  it("counts rate limits in Redis, with an expiry, and not in the database", async () => {
    const browser = system.browser();
    const wrong = () =>
      browser.post("/api/auth/sign-in/email", {
        email: "nobody@example.test",
        password: "x".repeat(12),
      });
    const first = await inOrder([1, 2, 3, 4, 5], wrong);
    expect(first.map((response) => response.status)).toEqual([401, 401, 401, 401, 401]);
    const limited = await browser.post("/api/auth/sign-in/email", {
      email: "nobody@example.test",
      password: "x".repeat(12),
    });
    expect(limited.status).toBe(429);

    const keys = await client.keys(`${browser.address}*sign-in/email`);
    expect(keys).toHaveLength(1);
    expect(await client.ttl(keys[0] ?? "")).toBeGreaterThan(0);
    expect(await cluster.sql`select 1 from rate_limit`).toHaveLength(0);
  });

  it("serves the adapter's whole contract against a real server", async () => {
    const storage = buildSecondaryStorage(client);
    await storage.set("k1", "v1", 60);
    expect(await storage.get("k1")).toBe("v1");
    expect(await client.ttl("k1")).toBeGreaterThan(0);
    expect(await storage.getAndDelete("k1")).toBe("v1");
    expect(await storage.get("k1")).toBeNull();

    await storage.set("k2", "v2");
    expect(await client.ttl("k2")).toBe(-1);
    await storage.delete("k2");
    expect(await storage.get("k2")).toBeNull();

    expect(await storage.increment("c1", 30)).toBe(1);
    expect(await storage.increment("c1", 30)).toBe(2);
    expect(await client.ttl("c1")).toBeGreaterThan(0);
  });

  it("fails open when Redis is not answering", async () => {
    const dead = new Redis(`redis://127.0.0.1:${await freePort()}`, {
      enableOfflineQueue: false,
      maxRetriesPerRequest: 0,
      retryStrategy: () => null,
    });
    dead.on("error", () => undefined);
    const storage = buildSecondaryStorage(dead);
    expect(await storage.get("k")).toBeNull();
    expect(await storage.getAndDelete("k")).toBeNull();
    expect(await storage.increment("k", 10)).toBe(1);
    await storage.set("k", "v", 10);
    await storage.delete("k");
    dead.disconnect();
  });
});
