import type { Redis } from "ioredis";

const INCREMENT_SCRIPT = `
local count = redis.call('INCR', KEYS[1])
if count == 1 then redis.call('EXPIRE', KEYS[1], ARGV[1]) end
return count
`;

/**
 * Better Auth keeps sessions and rate-limit counters in Redis through this adapter. Postgres stays
 * the source of truth for sessions (`storeSessionInDatabase`), so a Redis miss or outage falls back
 * to the database instead of signing everyone out.
 *
 * Every call fails open: Redis being slow or down degrades to "no cache, limits not enforced for a
 * moment" and never fails a request.
 */
export function buildSecondaryStorage(client: Redis) {
  return {
    async get(key: string): Promise<string | null> {
      try {
        return await client.get(key);
      } catch {
        return null;
      }
    },

    /** GETDEL when the server has it (Redis 6.2+), otherwise a get-and-delete transaction. */
    async getAndDelete(key: string): Promise<string | null> {
      try {
        return await client.getdel(key);
      } catch {
        try {
          const rows = await client.multi().get(key).del(key).exec();
          const value = rows?.[0]?.[1];
          return typeof value === "string" ? value : null;
        } catch {
          return null;
        }
      }
    },

    /**
     * INCR and the one-time EXPIRE run as a single script so the counter always gets a TTL and
     * concurrent requests cannot all pass on a stale read. A failed increment returns 1: with Redis
     * unreachable the limit is skipped rather than every request being blocked.
     */
    async increment(key: string, ttl: number): Promise<number> {
      try {
        const count = await client.eval(INCREMENT_SCRIPT, 1, key, ttl);
        const parsed = Number(count);
        return Number.isFinite(parsed) ? parsed : 1;
      } catch {
        return 1;
      }
    },

    async set(key: string, value: string, ttl?: number): Promise<void> {
      try {
        if (ttl && ttl > 0) await client.set(key, value, "EX", ttl);
        else await client.set(key, value);
      } catch {
        // Cached writes are an optimisation; losing one is harmless.
      }
    },

    async delete(key: string): Promise<void> {
      try {
        await client.del(key);
      } catch {
        // The TTL still expires the key if this delete never lands.
      }
    },
  };
}
