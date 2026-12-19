#!/usr/bin/env node
/* Lists the `/v1/...` addresses the web app names that the Rust API (services/api/openapi.json)
   does not serve. Usage: node scripts/check/web-api-paths.mjs [dir-filter] */
import { readFileSync, readdirSync, statSync } from "node:fs";
import { join, relative } from "node:path";

const root = new URL("../..", import.meta.url).pathname;
const spec = JSON.parse(readFileSync(join(root, "apps/api/services/api/openapi.json"), "utf8"));
const served = Object.keys(spec.paths).map((path) => path.split("/").filter(Boolean));
const filter = process.argv[2] ?? "";

/** Where an interpolation stood in the address; it may be a whole segment or only part of one. */
const HOLE = "\u0000";

function* walk(dir) {
  for (const name of readdirSync(dir)) {
    const path = join(dir, name);
    if (statSync(path).isDirectory()) {
      if (name !== "node_modules") yield* walk(path);
    } else if (/\.(ts|tsx)$/.test(name) && !/\.test\./.test(name)) yield path;
  }
}

/** The text of the literal that opens at `start` (a quote or backtick), each `${...}` as HOLE. */
function literalAt(text, start) {
  const quote = text[start];
  let out = "";
  for (let i = start + 1; i < text.length; i += 1) {
    const char = text[i];
    if (char === "\\") i += 1;
    else if (char === quote) return out;
    else if (quote === "`" && char === "$" && text[i + 1] === "{") {
      let depth = 0;
      for (i += 1; i < text.length; i += 1) {
        if (text[i] === "{") depth += 1;
        else if (text[i] === "}" && (depth -= 1) === 0) break;
      }
      out += HOLE;
    } else out += char;
  }
  return out;
}

const matchesSegment = (named, route) => {
  if (/^\{.+\}$/.test(route)) return true;
  const pattern = named
    .split(HOLE)
    .map((part) => part.replace(/[.*+?^${}()|[\]\\]/g, "\\$&"))
    .join(".*");
  return new RegExp(`^${pattern}$`).test(route);
};

/** An address counts as served when its segments are the start of a served path: a base such as
 *  "/v1/staff" is completed where it is used. */
const isServed = (address) => {
  const named = address.split("/").filter(Boolean);
  return served.some(
    (path) =>
      path.length >= named.length && named.every((segment, i) => matchesSegment(segment, path[i])),
  );
};

/** Every address a file names: whole `/v1/...` literals, and each literal path handed to a caller
 *  made with `apiArea("/v1/area", ...)`, which the caller puts behind its base. */
function* addressesIn(text) {
  for (const match of text.matchAll(/[`"']\/v1\//g)) yield literalAt(text, match.index);
  const areas = text.matchAll(
    /\b(?:const|let)\s+(\w+)\s*=\s*apiArea\(\s*(["'`])(\/v1\/[^"'`]*)\2/g,
  );
  for (const [, name, , base] of areas) {
    for (const call of text.matchAll(new RegExp(`(?<![\\w.])${name}\\(\\s*["'\`]`, "g"))) {
      yield base + literalAt(text, call.index + call[0].length - 1);
    }
  }
}

let missing = 0;
for (const file of walk(join(root, "apps/web/src"))) {
  if (!file.includes(filter)) continue;
  for (const literal of addressesIn(readFileSync(file, "utf8"))) {
    const address = literal.replace(/[?#].*$/, "");
    if (address === "/v1" || isServed(address)) continue;
    missing += 1;
    console.log(`${relative(root, file)}: ${literal.replaceAll(HOLE, "${…}")}`);
  }
}
console.log(missing === 0 ? "every named address is served" : `${missing} not served`);
process.exitCode = missing === 0 ? 0 : 1;
