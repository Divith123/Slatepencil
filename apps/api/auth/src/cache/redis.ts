import { Redis } from "ioredis";
import type { AuthConfig } from "../config.js";
import { redisTlsFor } from "../database/tls.js";
import { describeError, type Logger } from "../log.js";
import { reconnectDelay } from "./reconnect.js";

/** The shared connection, or null while Redis is switched off or its address is rejected. */
export function connectRedis(config: AuthConfig["redis"], logger: Logger): Redis | null {
  if (!config.enabled) {
    logger.info("Redis switched off (REDIS_ENABLED=false or no REDIS_URL)");
    return null;
  }

  let warned = false;
  let connected = false;
  try {
    const tls = redisTlsFor(config.url);
    const connection = new Redis(config.url, {
      ...(tls ? { tls } : {}),
      lazyConnect: true,
      // A connection left idle is dropped by routers and load balancers without a word; the next
      // command then waits for a timeout. Probing keeps it alive and shows the drop early.
      keepAlive: 10_000,
      connectTimeout: 1500,
      // Commands reject rather than queue while Redis is down, so a request never waits on a
      // cache that cannot answer.
      enableOfflineQueue: false,
      maxRetriesPerRequest: 1,
      retryStrategy: reconnectDelay,
    });
    connection.on("error", (error: Error) => {
      if (warned) return;
      warned = true;
      logger.warn(`Redis is not answering, caching stays off: ${describeError(error)}`);
    });
    connection.on("ready", () => {
      if (connected && !warned) return;
      connected = true;
      logger.info(warned ? "Redis is answering again, caching is back on" : "Redis connected");
      warned = false;
    });
    void connection.connect().catch(() => undefined);
    return connection;
  } catch (error) {
    logger.warn(`Redis URL rejected: ${describeError(error)}`);
    return null;
  }
}
