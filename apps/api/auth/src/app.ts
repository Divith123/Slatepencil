import { createAuth } from "./auth.js";
import { connectRedis } from "./cache/redis.js";
import { buildSecondaryStorage } from "./cache/secondary-storage.js";
import type { AuthConfig } from "./config.js";
import { createDatabase } from "./database/client.js";
import { createHandler } from "./http/handler.js";
import { createLogger, type Logger } from "./log.js";
import { createMailer } from "./mail/mailer.js";
import type { Mailer } from "./mail/types.js";

const KEEP_WARM_EVERY_MS = 25_000;

export interface App {
  /** One request in, one answer out; `peer` is the socket address, or null when there is none. */
  handle(request: Request, peer: string | null): Promise<Response>;
  /** Whether the database answers a query. */
  ready(): Promise<boolean>;
  /**
   * Keeps one connection to Postgres and one to Redis in use. When they are a long way off, a
   * connection idle for a few minutes is dropped silently and the first request after the pause pays
   * for finding out. One cheap query and one ping every half minute avoid that. Returns the stop.
   */
  keepWarm(): () => void;
  close(): Promise<void>;
}

/**
 * Builds the sign-in host from its settings: the database pool, the cache, the mail transport and
 * better-auth on top of them. Nothing is listening yet; `main.ts` puts a server in front.
 */
export function createApp(
  config: AuthConfig,
  overrides: { mailer?: Mailer; logger?: Logger } = {},
): App {
  const logger = overrides.logger ?? createLogger({ json: config.isProd });
  const { sql, db } = createDatabase(config);
  const redis = connectRedis(config.redis, logger);
  const mailer = overrides.mailer ?? createMailer(config.email, logger);
  const auth = createAuth({
    db,
    sql,
    mailer,
    logger,
    settings: config,
    secondaryStorage: redis ? buildSecondaryStorage(redis) : undefined,
  });

  const ready = async (): Promise<boolean> => {
    try {
      await sql`select 1`;
      return true;
    } catch {
      return false;
    }
  };

  return {
    handle: createHandler({ auth, config, logger, ready }),
    ready,
    keepWarm() {
      const timer = setInterval(() => {
        void ready();
        void redis?.ping().catch(() => undefined);
      }, KEEP_WARM_EVERY_MS);
      timer.unref();
      return () => clearInterval(timer);
    },
    async close() {
      await Promise.allSettled([
        sql.end({ timeout: 5 }),
        redis ? redis.quit().catch(() => redis.disconnect()) : undefined,
      ]);
    },
  };
}
