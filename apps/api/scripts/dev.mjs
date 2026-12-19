import { spawn } from "node:child_process";
import { mkdtempSync, rmSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const apiDir = fileURLToPath(new URL("../", import.meta.url));
const authDir = join(apiDir, "auth");

const bind = process.env.SLATEPENCIL_API_BIND || "127.0.0.1:4100";
const apiOrigin = `http://${bind}`;
const webPort = Number(process.env.SLATEPENCIL_WEB_PORT ?? "3000");
if (!Number.isInteger(webPort) || webPort < 1 || webPort > 65535) {
  throw new Error("SLATEPENCIL_WEB_PORT must be a TCP port from 1 to 65535.");
}
const publicOrigin =
  process.env.SLATEPENCIL_DEV_API_ONLY === "1" ? apiOrigin : `http://localhost:${webPort}`;
if (!process.env.DATABASE_URL) {
  throw new Error("Set DATABASE_URL in the root .env before starting development.");
}
if (!process.env.BETTER_AUTH_SECRET) {
  throw new Error("Set BETTER_AUTH_SECRET in the root .env before starting development.");
}

const children = new Set();
function start(command, args, cwd, env) {
  return new Promise((resolve, reject) => {
    const child = spawn(command, args, { cwd, env, stdio: "inherit" });
    children.add(child);
    child.once("error", reject);
    child.once("close", (code, signal) => {
      children.delete(child);
      resolve(code ?? (signal === "SIGINT" ? 130 : 1));
    });
  });
}

let interrupted = false;
function stop() {
  for (const child of children) child.kill("SIGTERM");
  setTimeout(() => {
    for (const child of children) child.kill("SIGKILL");
  }, 12_000).unref();
}

for (const signal of ["SIGINT", "SIGTERM"]) {
  process.once(signal, () => {
    interrupted = true;
    stop();
  });
}

// Use a short, private directory so the path fits within macOS's Unix socket limit.
const scratch = mkdtempSync("/tmp/slate-dev-");
const socket = join(scratch, "auth.sock");
const services = [];
try {
  services.push(
    start(process.execPath, ["dist/main.js"], authDir, {
      ...process.env,
      BETTER_AUTH_URL: process.env.BETTER_AUTH_URL ?? publicOrigin,
      WEB_URL: process.env.WEB_URL ?? publicOrigin,
      SLATEPENCIL_AUTH_SOCKET: socket,
    }),
    start("cargo", ["run", "--locked", "-p", "api"], apiDir, {
      ...process.env,
      SLATEPENCIL_API_BIND: bind,
      SLATEPENCIL_AUTH_SOCKET: socket,
    }),
  );
  const firstExit = await Promise.race(services);
  process.exitCode = interrupted ? 0 : firstExit || 1;
} catch (error) {
  if (!interrupted) {
    console.error(error.message);
    process.exitCode = 1;
  }
} finally {
  stop();
  await Promise.allSettled(services);
  rmSync(scratch, { recursive: true, force: true });
}
