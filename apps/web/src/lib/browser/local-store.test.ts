import { describe, expect, it } from "vitest";
import { storedSize } from "./local-store";

const LIMITS = { min: 200, max: 600, default: 320 };

describe("a remembered size", () => {
  it("keeps a usable width within its limits", () => {
    expect(storedSize("420", LIMITS)).toBe(420);
    expect(storedSize("90", LIMITS)).toBe(200);
    expect(storedSize("9000", LIMITS)).toBe(600);
  });

  it("falls back to the default for nothing or nonsense", () => {
    for (const stored of [null, "", "wide", "-5", "0", "NaN", "Infinity"]) {
      expect(storedSize(stored, LIMITS), String(stored)).toBe(320);
    }
  });
});
