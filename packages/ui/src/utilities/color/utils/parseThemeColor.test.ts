import { describe, expect, test } from "vitest";

import { parseThemeColor } from "./parseThemeColor";

describe("parseThemeColor", () => {
  test("accepts declared main color names", () => {
    expect(parseThemeColor("pink")).toBe("pink");
    expect(parseThemeColor("gray")).toBe("gray");
    expect(parseThemeColor("ruby")).toBe("ruby");
  });

  test("falls back to the default color for invalid input", () => {
    expect(parseThemeColor("not-a-color")).toBe("gray");
    expect(parseThemeColor("Blue")).toBe("gray");
    expect(parseThemeColor("")).toBe("gray");
    expect(parseThemeColor(null)).toBe("gray");
    expect(parseThemeColor(undefined)).toBe("gray");
  });
});
