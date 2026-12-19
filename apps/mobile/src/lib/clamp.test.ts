import { describe, expect, test } from "vitest";
import { clamp } from "./clamp";

describe("clamp", () => {
  test("holds a value between min and max", () => {
    expect(clamp(5, 0, 10)).toBe(5);
    expect(clamp(-3, 0, 10)).toBe(0);
    expect(clamp(42, 0, 10)).toBe(10);
  });

  test("rounds to the nearest integer", () => {
    expect(clamp(4.4, 0, 10)).toBe(4);
    expect(clamp(4.6, 0, 10)).toBe(5);
    expect(clamp(-0.4, 0, 10)).toBe(0);
  });
});
