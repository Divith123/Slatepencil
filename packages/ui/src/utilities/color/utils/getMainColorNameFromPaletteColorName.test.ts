import { describe, expect, test } from "vitest";

import { getMainColorNameFromPaletteColorName } from "./getMainColorNameFromPaletteColorName";

describe("getMainColorNameFromPaletteColorName", () => {
  test("strips the trailing shade number", () => {
    expect(getMainColorNameFromPaletteColorName("pink500")).toBe("pink");
    expect(getMainColorNameFromPaletteColorName("gray10")).toBe("gray");
  });

  test("keeps names without a shade suffix", () => {
    expect(getMainColorNameFromPaletteColorName("iris")).toBe("iris");
    expect(getMainColorNameFromPaletteColorName("gray")).toBe("gray");
  });
});
