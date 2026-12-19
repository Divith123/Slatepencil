import { existsSync, readdirSync, readFileSync, statSync } from "node:fs";
import { dirname, join, relative, resolve, sep } from "node:path";
import { fileURLToPath } from "node:url";

/**
 * The edges between workspaces, held to the rules the code already follows. Every import in every
 * workspace is read and checked against these, and a break names the file, the line and the rule:
 *
 *   1. No relative import leaves its workspace. Another workspace is reached by its package name.
 *   2. A workspace imports only the `@repo/*` packages its own package.json declares.
 *   3. It reaches them only through paths the target publishes in `exports`: no `@repo/ui/src/...`,
 *      no `dist`, no file that merely happens to exist.
 *   4. No package depends on an app, and no app on another app.
 *   5. The browser reads the backend password policy as data. Its JSON file is the only cross-app import.
 *   6. No string in any workspace's source points into another workspace's tree (a `new URL(...)`,
 *      a `readFileSync`, a future dynamic import): `../packages/...` and `../apps/...` path strings
 *      are as much a cross-workspace edge as an import. The few reads that are deliberate live in
 *      ALLOWED_PATH_READS, each with a reason that can be checked.
 *
 *   7. Inside `apps/web/src`, dependencies point from the volatile to the stable: `lib/` imports
 *      nothing from `routes/`, and `routes/_components/` imports nothing from a feature in
 *      `routes/_workspace/<feature>/`. What several features share (the classes, the members, the
 *      students a list shows) lives in `lib/directory`, not in the feature that happened to own it.
 *   8. A feature reaches another feature's `_lib` or `_components` only through a pair listed in
 *      WEB_FEATURE_EDGES with its reason, and so does the workspace shell (`_workspace/_components`
 *      and `_workspace/_lib`, written `shell`). The list may shrink; a new pair is a design decision
 *      to make in the open.
 *
 * It reads source files and package.json files only; it installs and builds nothing.
 */

const root = fileURLToPath(new URL("../..", import.meta.url));
const WORKSPACES = [
  "apps/api/auth",
  "apps/desktop",
  "apps/web",
  "apps/mobile",
  "apps/site",
  "packages/ui",
  "packages/i18n",
  "packages/typescript-config",
];
const SKIP_DIRS = new Set(["node_modules", ".next", ".turbo", "dist", ".expo", "coverage", ".git"]);
const SOURCE = /\.(ts|tsx|js|jsx|mjs|cjs)$/;

const manifests = Object.fromEntries(
  WORKSPACES.filter((w) => existsSync(join(root, w, "package.json"))).map((w) => [
    w,
    JSON.parse(readFileSync(join(root, w, "package.json"), "utf8")),
  ]),
);
const workspaceOf = Object.fromEntries(Object.entries(manifests).map(([w, m]) => [m.name, w]));

function walk(dir) {
  if (!existsSync(dir)) return [];
  return readdirSync(dir).flatMap((entry) => {
    // `.next`, `.next-verify`, `.next-e2e`: build output, wherever NEXT_DIST_DIR put it.
    if (SKIP_DIRS.has(entry) || entry.startsWith(".next")) return [];
    const path = join(dir, entry);
    if (statSync(path).isDirectory()) return walk(path);
    return SOURCE.test(path) && !path.endsWith(".d.ts") ? [path] : [];
  });
}

/** Whether `subpath` (`""`, `"money"`, `"components/Button"`) is published by a package's `exports`. */
function publishes(manifest, subpath) {
  const exportsMap = manifest.exports;
  if (!exportsMap || typeof exportsMap !== "object") return subpath === "";
  const key = subpath === "" ? "." : `./${subpath}`;
  return Object.keys(exportsMap).some((pattern) => {
    if (pattern === key) return true;
    if (!pattern.includes("*")) return false;
    const [head, tail] = pattern.split("*");
    return key.startsWith(head) && key.endsWith(tail) && key.length >= head.length + tail.length;
  });
}

const MODULE_SPECIFIER =
  /(?:\bimport|\bexport)\s+(?:type\s+)?(?:[^'"`;]*?\sfrom\s*)?["']([^"']+)["']|\bimport\s*\(\s*["'`]([^"'`$]+)|\brequire\s*\(\s*["']([^"']+)["']\s*\)/g;

/**
 * Cross-workspace path strings that are deliberate, with the reason each one exists. A read of a
 * generated artifact for a parity assertion is not an import edge; anything else reaching into
 * another workspace's tree by path is one, and belongs in the target's published exports instead.
 */
const ALLOWED_PATH_READS = new Map();
const CROSS_WORKSPACE_PATH = /["'`]((?:\.\.\/)+(?:apps|packages)\/[^"'`]*)["'`]/g;

/**
 * The feature-to-feature imports in `apps/web/src/routes/_workspace` that stay, each with why. Every
 * one points a screen at the domain it presents or summarises, and none points back.
 */
const WEB_FEATURE_EDGES = new Map([
  ["accounting>fees", "the journal groups receipts by the fee payment methods"],
  ["admission-leads>admissions", "the leads list is another view of the admissions applicants"],
  [
    "certificates>students",
    "preparing a certificate from a link starts from the student's whole record",
  ],
  ["dashboard>admissions", "the dashboard summarises each module's own numbers"],
  ["dashboard>attendance", "the dashboard summarises each module's own numbers"],
  ["dashboard>fees", "the dashboard summarises each module's own numbers"],
  ["home>my-tasks", "the home page opens with the tasks assigned to the person"],
  ["shell>ai", "the navigation lists the assistant's conversations"],
  ["shell>my-tasks", "the mobile navigation opens on what needs the person today"],
  ["shell>notices", "the header menu shows the latest notices"],
  ["my-tasks>requests", "a task row is a request, and is drawn and loaded as one"],
  ["report-cards>attendance", "a report card prints the attendance history"],
  ["report-cards>exams", "a report card is built from the exam results and their formatting"],
  ["settings>certificates", "the template settings edit what the certificates screen issues"],
]);
const webFeatureEdgesSeen = new Set();
const WEB_SRC = "apps/web/src/";
const FEATURE = /^apps\/web\/src\/routes\/_workspace\/([^/_][^/]*)\//;
const SHELL = /^apps\/web\/src\/routes\/_workspace\/_(?:components|lib)\//;

/** The repo-relative path a relative or `@/` import of an apps/web file names, or null. */
function webTarget(file, specifier) {
  const base = specifier.startsWith("@/")
    ? join(root, WEB_SRC, specifier.slice(2))
    : specifier.startsWith(".")
      ? resolve(dirname(file), specifier)
      : null;
  return base ? relative(root, base) : null;
}

function webLayerProblem(where, target) {
  if (where.startsWith(`${WEB_SRC}lib/`) && target.startsWith(`${WEB_SRC}routes/`)) {
    return "lib/ imports routes/ (rule 7: shared code does not depend on a screen)";
  }
  const from = FEATURE.exec(where)?.[1] ?? (SHELL.test(where) ? "shell" : undefined);
  const into = FEATURE.exec(target)?.[1];
  if (where.startsWith(`${WEB_SRC}routes/_components/`) && into) {
    return `routes/_components imports the ${into} feature (rule 7: move what is shared out of ${into}, to lib/directory or routes/_components)`;
  }
  if (from && into && from !== into) {
    const pair = `${from}>${into}`;
    webFeatureEdgesSeen.add(pair);
    if (!WEB_FEATURE_EDGES.has(pair)) {
      return `${from} imports the ${into} feature (rule 8: share it from lib/directory or routes/_components, or add ${pair} to WEB_FEATURE_EDGES with a reason)`;
    }
  }
  return null;
}

const problems = [];
const pathReadsSeen = new Set();
let imports = 0;
let files = 0;

for (const workspace of WORKSPACES) {
  const manifest = manifests[workspace];
  if (!manifest) continue;
  const declared = new Set(
    ["dependencies", "devDependencies", "peerDependencies"].flatMap((section) =>
      Object.keys(manifest[section] ?? {}),
    ),
  );

  for (const file of walk(join(root, workspace))) {
    files += 1;
    const text = readFileSync(file, "utf8");
    const where = relative(root, file);
    const lines = text.split("\n");
    const lineOf = (index) => text.slice(0, index).split("\n").length;

    for (const match of text.matchAll(MODULE_SPECIFIER)) {
      const specifier = match[1] ?? match[2] ?? match[3];
      if (!specifier) continue;
      // A string inside a template literal that a generator writes out is not an import of this file.
      const line = lines[lineOf(match.index) - 1] ?? "";
      if (/^\s*[`+]|`\s*[,;]?\s*$/.test(line) && line.includes("`")) continue;
      imports += 1;
      const at = `${where}:${lineOf(match.index)}`;

      if (workspace === "apps/web") {
        const target = webTarget(file, specifier);
        const broken = target && webLayerProblem(where, target);
        if (broken) problems.push(`${at}  ${broken}`);
      }

      if (specifier.startsWith(".")) {
        const target = resolve(dirname(file), specifier);
        const inside =
          target === join(root, workspace) || target.startsWith(join(root, workspace) + sep);
        const passwordPolicy =
          (where === "apps/web/src/lib/auth/password-policy.ts" ||
            where === "apps/api/auth/src/auth.ts") &&
          target === join(root, "apps/api/crates/domain-core/src/password-policy.json");
        if (!inside && !passwordPolicy) {
          problems.push(
            `${at}  imports "${specifier}", which leaves ${workspace} (rule 1: use the package name)`,
          );
        }
        continue;
      }

      // The package a bare specifier names: `@repo/ui/x` is @repo/ui, `api/x` is api, `react` is react.
      const parts = specifier.split("/");
      const packageName = specifier.startsWith("@") ? parts.slice(0, 2).join("/") : parts[0];
      const subpath = parts.slice(specifier.startsWith("@") ? 2 : 1).join("/");
      const target = workspaceOf[packageName];

      if (!target) {
        if (specifier.startsWith("@repo/")) {
          problems.push(
            `${at}  imports "${specifier}", which is not a workspace of this repository`,
          );
        }
        continue;
      }

      if (packageName !== manifest.name && !declared.has(packageName)) {
        problems.push(
          `${at}  imports ${packageName}, which ${workspace}/package.json does not declare (rule 2)`,
        );
      }
      if (target.startsWith("apps/") && target !== workspace) {
        problems.push(`${at}  imports ${packageName}, an app (rule 4: nothing depends on an app)`);
      }
      if (packageName !== manifest.name && !publishes(manifests[target], subpath)) {
        problems.push(
          `${at}  imports "${specifier}", which ${packageName} does not publish in its exports (rule 3)`,
        );
      }
    }

    for (const match of text.matchAll(CROSS_WORKSPACE_PATH)) {
      const path = match[1];
      const at = `${where}:${lineOf(match.index)}`;
      const allowed = ALLOWED_PATH_READS.get(where);
      if (allowed) {
        pathReadsSeen.add(where);
        continue;
      }
      problems.push(
        `${at}  points at "${path}" (rule 6: reach another workspace through its package exports, ` +
          `or add a reasoned entry to ALLOWED_PATH_READS)`,
      );
    }
  }
}

for (const where of ALLOWED_PATH_READS.keys()) {
  if (!pathReadsSeen.has(where)) {
    problems.push(`${where}: the ALLOWED_PATH_READS exception is not needed any more`);
  }
}

for (const pair of WEB_FEATURE_EDGES.keys()) {
  if (!webFeatureEdgesSeen.has(pair)) {
    problems.push(`WEB_FEATURE_EDGES lists ${pair}, which no import uses any more: remove it`);
  }
}

if (problems.length > 0) {
  console.error(
    `check-boundaries failed (${problems.length}):\n` +
      problems.map((line) => `  - ${line}`).join("\n"),
  );
  process.exit(1);
}
console.log(
  `check-boundaries OK: ${imports} imports in ${files} files across ${Object.keys(manifests).length} workspaces.`,
);
