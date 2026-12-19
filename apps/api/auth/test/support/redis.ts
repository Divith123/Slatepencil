import { spawn, type ChildProcess } from "node:child_process";
import { existsSync, mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { connect } from "node:net";
import { freePort } from "./ports.js";
import { until } from "./wait.js";

export interface RedisServer {
  readonly url: string;
  stop(): Promise<void>;
}

/** The path of a `redis-server` on this machine, if there is one. */
export function findRedisServer(): string | undefined {
  const named = process.env.SLATEPENCIL_REDIS_SERVER;
  const candidates = [named, "/opt/homebrew/bin/redis-server", "/usr/local/bin/redis-server"];
  return candidates.find((path) => path !== undefined && existsSync(path));
}

function listening(port: number): Promise<void> {
  return until(
    () =>
      new Promise<boolean>((resolve) => {
        const socket = connect({ port, host: "127.0.0.1" });
        socket.once("connect", () => {
          socket.destroy();
          resolve(true);
        });
        socket.once("error", () => resolve(false));
      }),
    `Redis on port ${port}`,
    { tries: 100, everyMs: 50 },
  );
}

/**
 * A throw-away Redis on 127.0.0.1 and a free port, with nothing written to disk, for one test file.
 * It is a child of this process and is killed when the process ends.
 */
export async function startRedis(binary: string): Promise<RedisServer> {
  const dir = mkdtempSync(join(tmpdir(), "sp-auth-redis-"));
  const port = await freePort();
  const child: ChildProcess = spawn(
    binary,
    [
      "--port",
      String(port),
      "--bind",
      "127.0.0.1",
      "--save",
      "",
      "--appendonly",
      "no",
      "--dir",
      dir,
    ],
    { stdio: "ignore" },
  );
  const killNow = () => child.kill("SIGKILL");
  process.on("exit", killNow);

  const url = `redis://127.0.0.1:${port}`;
  try {
    await listening(port);
  } catch (error) {
    killNow();
    rmSync(dir, { recursive: true, force: true });
    throw error;
  }

  return {
    url,
    async stop() {
      process.off("exit", killNow);
      child.kill("SIGTERM");
      await new Promise((resolve) => child.once("exit", resolve));
      rmSync(dir, { recursive: true, force: true });
    },
  };
}
