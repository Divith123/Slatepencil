#!/usr/bin/env node
/**
 * How much of the retired NestJS API the Rust API lists. A route counts as listed when
 * services/api/openapi.json (generated from the handlers) lists its method and `/v1` path. The
 * list of retired routes is services/api/route-map.json, frozen when the NestJS API was removed.
 *
 *   pnpm --filter api run routes           print progress per module
 *   pnpm --filter api run routes -- --complete   exit 1 unless EVERY legacy route is listed
 *
 * Serving a route is necessary, not sufficient: the route's tests must also pass. Both files are
 * read as listings only; this does not call any handler.
 */
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const api = fileURLToPath(new URL("..", import.meta.url));
const { routes } = JSON.parse(readFileSync(join(api, "services/api/route-map.json"), "utf8"));
const { paths } = JSON.parse(readFileSync(join(api, "services/api/openapi.json"), "utf8"));

const listed = (route) => Boolean(paths[route.path]?.[route.method.toLowerCase()]);
const byModule = new Map();
for (const route of routes) {
  const row = byModule.get(route.module) ?? { total: 0, served: 0 };
  row.total += 1;
  if (listed(route)) row.served += 1;
  byModule.set(route.module, row);
}

const rows = [...byModule].toSorted((a, b) => b[1].total - a[1].total);
const width = Math.max(...rows.map(([name]) => name.length));
for (const [name, row] of rows) {
  const bar = "#".repeat(Math.round((row.served / row.total) * 20)).padEnd(20, ".");
  console.log(
    `${name.padEnd(width)}  ${bar}  ${String(row.served).padStart(3)}/${String(row.total).padEnd(3)}`,
  );
}
const done = rows.reduce((sum, [, row]) => sum + row.served, 0);
console.log(
  `\n${done} of ${routes.length} legacy routes are listed in services/api/openapi.json. This is a listing only: it does not show that a handler behaves like the retired one.`,
);

if (process.argv.includes("--complete") && done !== routes.length) {
  console.error(`check-route-parity: ${routes.length - done} legacy routes are not listed yet.`);
  process.exit(1);
}
