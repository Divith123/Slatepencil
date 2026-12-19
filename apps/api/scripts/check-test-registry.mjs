/**
 * Cargo builds a test binary from `tests/<name>.rs` and `tests/<name>/main.rs` on its own. A test file
 * kept deeper, in a subfolder that groups tests by area, is built only if `Cargo.toml` lists it in a
 * `[[test]]` table. Without the entry the file compiles nowhere and its tests never run, and nothing
 * says so. This fails when a file that holds tests is neither found by Cargo nor listed.
 *
 *   node scripts/check-test-registry.mjs
 */
import { existsSync, readdirSync, readFileSync, statSync } from "node:fs";
import { join, relative } from "node:path";
import { fileURLToPath } from "node:url";

const api = fileURLToPath(new URL("..", import.meta.url));
const TEST_ATTRIBUTE = /#\[(?:tokio::|sqlx::|rstest::)?test\b/;
const manifests = ["crates", "services"]
  .flatMap((group) => readdirSync(join(api, group)).map((name) => join(api, group, name)))
  .filter((dir) => existsSync(join(dir, "Cargo.toml")) && existsSync(join(dir, "tests")));

const problems = [];
let binaries = 0;
for (const crate of manifests) {
  const listed = new Set(
    [...readFileSync(join(crate, "Cargo.toml"), "utf8").matchAll(/^path\s*=\s*"([^"]+)"/gm)].map(
      (m) => m[1],
    ),
  );
  for (const path of listed) {
    if (!existsSync(join(crate, path)))
      problems.push(`${relative(api, crate)}/Cargo.toml lists ${path}, which does not exist`);
  }
  const files = [];
  const collect = (dir) => {
    for (const name of readdirSync(dir)) {
      const path = join(dir, name);
      if (statSync(path).isDirectory()) collect(path);
      else if (name.endsWith(".rs")) files.push(path);
    }
  };
  collect(join(crate, "tests"));
  for (const file of files) {
    const inside = relative(join(crate, "tests"), file).split("/");
    const found = inside.length === 1 || (inside.length === 2 && inside[1] === "main.rs");
    const registered = listed.has(relative(crate, file));
    if (found || registered) {
      binaries += 1;
      continue;
    }
    if (TEST_ATTRIBUTE.test(readFileSync(file, "utf8"))) {
      problems.push(
        `${relative(api, file)} holds tests but Cargo does not build it: add a [[test]] table for it to ${relative(api, crate)}/Cargo.toml`,
      );
    }
  }
}

if (problems.length > 0) {
  console.error(problems.map((line) => `- ${line}`).join("\n"));
  process.exit(1);
}
console.log(
  `check-test-registry OK: every test file in ${manifests.length} crates is built (${binaries} test roots).`,
);
