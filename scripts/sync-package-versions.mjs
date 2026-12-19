import { execFileSync } from "node:child_process";
import { readFileSync, writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

const root = new URL("../", import.meta.url);
const check = process.argv.includes("--check");
const read = (path) => readFileSync(new URL(path, root), "utf8");
const packageVersion = (app) => JSON.parse(read(`${app}/package.json`)).version;
const stale = [];

for (const { app, crate, workspace } of [
  { app: "apps/api", crate: "apps/api/services/api", workspace: "apps/api" },
  { app: "apps/desktop", crate: "apps/desktop/src-tauri", workspace: "apps/desktop/src-tauri" },
]) {
  const manifest = `${crate}/Cargo.toml`;
  const lock = `${workspace}/Cargo.lock`;
  const toml = read(manifest);
  const header = /^\[package\]\s*\n([^[]+)/m.exec(toml)?.[1];
  const crateName = /^name = "([^"]+)"/m.exec(header ?? "")?.[1];
  const oldVersion = /^version = "([^"]+)"/m.exec(header ?? "")?.[1];
  if (!crateName || !oldVersion) throw new Error(`Missing package name or version in ${manifest}`);

  const version = packageVersion(app);
  const locked = read(lock)
    .split("[[package]]")
    .some(
      (entry) =>
        /^source = /m.test(entry) === false &&
        entry.includes(`\nname = "${crateName}"\nversion = "${version}"\n`),
    );

  if (check) {
    if (oldVersion !== version) stale.push(manifest);
    if (!locked) stale.push(lock);
    continue;
  }
  if (oldVersion !== version) {
    const updated = header.replace(/^version = "[^"]+"/m, `version = "${version}"`);
    writeFileSync(new URL(manifest, root), toml.replace(header, updated));
  }
  if (!locked) {
    execFileSync("cargo", ["update", "--offline", "--workspace"], {
      cwd: fileURLToPath(new URL(`${workspace}/`, root)),
      stdio: "inherit",
    });
  }
}

const expoPath = "apps/mobile/app.json";
const mobileVersion = packageVersion("apps/mobile");
const expo = JSON.parse(read(expoPath));
if (expo.expo.version !== mobileVersion) {
  if (check) stale.push(expoPath);
  else {
    expo.expo.version = mobileVersion;
    writeFileSync(new URL(expoPath, root), JSON.stringify(expo, null, 2) + "\n");
  }
}

if (stale.length > 0) {
  console.error(`Run pnpm version-packages to synchronize ${stale.join(", ")}`);
  process.exitCode = 1;
}
