import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { describe, expect, it } from "vitest";

import { CEILING, SHOW_AFTER_MS } from "./loading-progress";

const css = readFileSync("public/boot-loader.css", "utf8");
const html = readFileSync("index.html", "utf8");
const tokens = readFileSync(
  createRequire(import.meta.url).resolve("@repo/ui/theme-light.css"),
  "utf8",
);

describe("the loader in index.html", () => {
  it("waits as long as the app's own loaders", () => {
    expect([...css.matchAll(/\s(\d+)ms\s+(?:forwards|both)/g)].map((m) => Number(m[1]))).toEqual([
      SHOW_AFTER_MS,
      SHOW_AFTER_MS,
    ]);
  });

  it("climbs to the same share", () => {
    expect(css).toContain(`--boot-share: ${CEILING};`);
  });

  it("uses only tokens that exist in the theme", () => {
    const used = new Set([...css.matchAll(/var\((--t-[a-z0-9_-]+)\)/gi)].map((m) => m[1]));
    expect(used.size).toBeGreaterThan(8);
    for (const name of used) expect(tokens, name).toContain(`${name}:`);
  });

  it("links the stylesheet and holds both logos", () => {
    expect(html).toContain('href="/boot-loader.css"');
    expect(html).toContain('id="boot-loader"');
    expect(html).toContain("/brand/logo-lockup-light.svg");
    expect(html).toContain("/brand/logo-lockup-dark.svg");
  });
});
