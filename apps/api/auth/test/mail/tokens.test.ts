import { describe, expect, it } from "vitest";
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import {
  p3ToHex,
  RADIUS,
  themeValue,
  TOKENS,
  type TokenName,
} from "../../src/mail/templates/tokens.js";

const SHEET = readFileSync(fileURLToPath(import.meta.resolve("@repo/ui/theme-light.css")), "utf8");

/** The value of `--t-<name>` in the generated light theme. */
function token(name: string): string {
  const match = new RegExp(`--t-${name}:\\s*([^;]+);`).exec(SHEET);
  if (!match?.[1]) throw new Error(`--t-${name} is not in the light theme`);
  return match[1].trim();
}

describe("the mail tokens", () => {
  for (const name of Object.keys(TOKENS) as TokenName[]) {
    it(`${name} matches the light theme`, () => {
      expect(token(name)).toBe(themeValue(name));
    });
  }

  it("uses the design system radii", () => {
    for (const [step, px] of Object.entries(RADIUS)) {
      expect(token(`border-radius-${step}`)).toBe(`${px}px`);
    }
  });

  it("converts display-P3 to sRGB", () => {
    expect(p3ToHex([1, 1, 1])).toBe("#ffffff");
    expect(p3ToHex([0.2, 0.2, 0.2])).toBe("#333333");
    expect(p3ToHex([0, 0, 0])).toBe("#000000");
  });
});
