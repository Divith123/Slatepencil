import { describe, expect, test } from "vitest";
import { readdirSync, readFileSync, statSync } from "node:fs";
import { join, relative } from "node:path";

/*
 * One way to write each thing, so a reader never has to work out whether two spellings mean the
 * same: every colour in design-tokens/ is display-p3 with three decimals.
 */

const ROOT = join(import.meta.dirname, "..", "..");

const walk = (directory: string, found: string[] = []): string[] => {
  for (const entry of readdirSync(directory)) {
    const path = join(directory, entry);
    if (statSync(path).isDirectory()) walk(path, found);
    else found.push(path);
  }
  return found;
};

/** The source with comments taken out, so prose may still quote a hex value. */
const code = (path: string) =>
  readFileSync(path, "utf8")
    .replace(/\/\*[\s\S]*?\*\//g, "")
    .replace(/(^|[^:"'`])\/\/.*$/gm, "$1");

const tokenFiles = walk(join(ROOT, "design-tokens")).filter((path) => path.endsWith(".ts"));

const offenders = (files: string[], pattern: RegExp) =>
  files.flatMap((file) =>
    [...code(file).matchAll(pattern)].map((match) => `${relative(ROOT, file)}: ${match[0]}`),
  );

describe("colour values", () => {
  test("design tokens write no hex, rgb() or hsl()", () => {
    expect(offenders(tokenFiles, /#[0-9a-fA-F]{3,8}\b|\b(?:rgba?|hsla?|oklch)\(/g)).toEqual([]);
  });

  test("every display-p3 colour has three decimals per channel and alpha", () => {
    const loose = offenders(tokenFiles, /color\(display-p3 [^)]*\)/g).filter(
      (entry) =>
        !/color\(display-p3 [01]\.\d{3} [01]\.\d{3} [01]\.\d{3}(?: \/ [01]\.\d{3})?\)$/.test(entry),
    );
    expect(loose).toEqual([]);
  });
});
