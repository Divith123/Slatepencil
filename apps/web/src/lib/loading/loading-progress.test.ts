import { describe, expect, it } from "vitest";

import { loadingProgress } from "./loading-progress";

describe("loadingProgress", () => {
  it("starts at zero", () => {
    expect(loadingProgress(0)).toBe(0);
    expect(loadingProgress(-50)).toBe(0);
  });

  it("only ever rises", () => {
    let last = -1;
    for (let ms = 0; ms <= 60_000; ms += 250) {
      const share = loadingProgress(ms);
      expect(share).toBeGreaterThanOrEqual(last);
      last = share;
    }
  });

  it("never reaches 100 by itself, however long the load takes", () => {
    expect(loadingProgress(10 * 60_000)).toBeLessThan(100);
    expect(loadingProgress(Number.MAX_SAFE_INTEGER)).toBe(92);
  });

  it("is a whole number the bar can print", () => {
    for (const ms of [1, 333, 1500, 4000]) expect(Number.isInteger(loadingProgress(ms))).toBe(true);
  });
});
