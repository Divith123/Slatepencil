import { createApp, type App } from "./app.js";
import { loadConfig } from "./config.js";
import { createLogger, describeError, type Logger } from "./log.js";
import { startServer, type RunningServer } from "./server.js";
import { isAbsolute } from "node:path";

const SHUTDOWN_DEADLINE_MS = 10_000;

/** Only what is wrong, in words that name the variable: never the environment itself. */
function refuseToStart(error: unknown): never {
  process.stderr.write(`auth-host cannot start. ${describeError(error)}\n`);
  process.exit(1);
}

function installShutdown(
  stop: () => Promise<void>,
  stopKeepingWarm: () => void,
  logger: Logger,
): void {
  let stopping = false;
  const shutdown = async (signal: string): Promise<void> => {
    if (stopping) return;
    stopping = true;
    logger.info("shutting down", { signal });
    setTimeout(() => {
      logger.error("shutdown took too long, exiting");
      process.exit(1);
    }, SHUTDOWN_DEADLINE_MS).unref();
    stopKeepingWarm();
    await stop();
    process.exit(0);
  };
  process.on("SIGTERM", () => void shutdown("SIGTERM"));
  process.on("SIGINT", () => void shutdown("SIGINT"));
}

let app: App;
let logger: Logger;
let server: RunningServer;
try {
  const config = loadConfig(process.env);
  const socketPath = process.env.SLATEPENCIL_AUTH_SOCKET;
  if (socketPath !== undefined && !isAbsolute(socketPath)) {
    throw new Error("SLATEPENCIL_AUTH_SOCKET must be an absolute socket path.");
  }
  if (socketPath) config.trustedProxies = ["127.0.0.1"];
  logger = createLogger({ json: config.isProd });
  app = createApp(config, { logger });
  server = await startServer(
    app,
    socketPath ? { socketPath } : { port: config.port, host: config.host },
    logger,
  );
} catch (error) {
  refuseToStart(error);
}

// A rejected promise nobody awaited, or an error thrown outside a request, is logged and stops the
// process: a broken process is replaced by the platform, not left half alive.
process.on("unhandledRejection", (reason) => {
  logger.error("Unhandled rejection", { error: describeError(reason) });
  process.exit(1);
});
process.on("uncaughtException", (error) => {
  logger.error("Uncaught exception", { error: describeError(error) });
  process.exit(1);
});

if (!(await app.ready())) {
  logger.warn("The database is not answering. /ready reports 503 until it does.");
}
logger.info("sign-in ready to receive requests", {
  transport: server.port === null ? "socket" : "tcp",
});

installShutdown(
  async () => {
    // Stops taking connections and lets the requests in flight finish, then the pools close.
    await server.stop();
    await app.close();
  },
  app.keepWarm(),
  logger,
);
