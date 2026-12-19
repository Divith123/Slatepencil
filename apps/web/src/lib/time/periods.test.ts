import { describe, expect, it } from "vitest";

import { periodRange } from "./periods";

describe("periodRange", () => {
  const today = "2026-03-15";
  it("has no bounds for all time", () => {
    expect(periodRange("", today)).toEqual({ from: "", to: "" });
  });
  it("counts back from today", () => {
    expect(periodRange("today", today)).toEqual({ from: today, to: today });
    expect(periodRange("week", today)).toEqual({ from: "2026-03-09", to: today });
    expect(periodRange("month", today)).toEqual({ from: "2026-03-01", to: today });
    expect(periodRange("year", today)).toEqual({ from: "2026-01-01", to: today });
  });
  it("covers the whole of last month", () => {
    expect(periodRange("last-month", today)).toEqual({ from: "2026-02-01", to: "2026-02-28" });
    expect(periodRange("last-month", "2026-01-10")).toEqual({
      from: "2025-12-01",
      to: "2025-12-31",
    });
    expect(periodRange("last-month", "2028-03-01")).toEqual({
      from: "2028-02-01",
      to: "2028-02-29",
    });
  });
  it("crosses the start of a month or year", () => {
    expect(periodRange("week", "2026-01-03")).toEqual({ from: "2025-12-28", to: "2026-01-03" });
  });
});
