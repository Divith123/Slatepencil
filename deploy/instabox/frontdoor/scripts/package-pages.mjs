// Assembles the two Cloudflare Pages deployments from a normal web/site build.
//
//   node scripts/package-pages.mjs [--web apps/web/dist] [--site apps/site/dist] [--out dist]
//
// The app is a static bundle plus one Pages Function. The function is the shared proxy with its
// import rewritten to the copy that sits next to it in the output directory. The site has no
// function: Pages serves it straight from its edge cache.
import { cp, mkdir, readFile, rm, stat, writeFile } from "node:fs/promises";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const root = resolve(here, "..");

function argument(name, fallback) {
  const index = process.argv.indexOf(`--${name}`);
  return index === -1 ? fallback : process.argv[index + 1];
}

const web = resolve(root, argument("web", "../../../apps/web/dist"));
const site = resolve(root, argument("site", "../../../apps/site/dist"));
const out = resolve(root, argument("out", "dist"));

async function exists(path) {
  try {
    await stat(path);
    return true;
  } catch {
    return false;
  }
}

for (const [label, path] of [
  ["web", web],
  ["site", site],
]) {
  if (!(await exists(resolve(path, "index.html")))) {
    console.error(`The ${label} build has no index.html: ${path}`);
    console.error("Run `pnpm exec turbo run build --filter=web --filter=site` first.");
    process.exit(1);
  }
}

await rm(out, { recursive: true, force: true });
await mkdir(out, { recursive: true });

const app = resolve(out, "app");
const pages = resolve(out, "site");
await cp(web, app, { recursive: true });
await cp(site, pages, { recursive: true });

await cp(resolve(root, "proxy.js"), resolve(app, "proxy.js"));
await cp(resolve(root, "pages/_headers"), resolve(app, "_headers"));
await cp(resolve(root, "site/_headers"), resolve(pages, "_headers"));

const worker = await readFile(resolve(root, "pages/_worker.js"), "utf8");
await writeFile(resolve(app, "_worker.js"), worker.replace('"../proxy.js"', '"./proxy.js"'));

console.log(`app  ${app}`);
console.log(`site ${pages}`);
