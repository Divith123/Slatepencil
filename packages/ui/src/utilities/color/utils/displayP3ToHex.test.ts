import { describe, expect, test } from "vitest";
import { displayP3ToHex } from "./displayP3ToHex";

describe("Display P3 colors for hex-only renderers", () => {
  test("converts neutral colors and clips out-of-gamut primary channels", () => {
    expect(displayP3ToHex("color(display-p3 0.000 0.000 0.000)")).toBe("#000000");
    expect(displayP3ToHex("color(display-p3 1.000 1.000 1.000)")).toBe("#ffffff");
    expect(displayP3ToHex("color(display-p3 1.000 0.000 0.000)")).toBe("#ff0000");
  });
  test("accepts a hex override and rejects unresolved CSS references", () => {
    expect(displayP3ToHex("#AABBCC")).toBe("#AABBCC");
    expect(() => displayP3ToHex("var(--t-accent-accent9)")).toThrow();
  });
});
