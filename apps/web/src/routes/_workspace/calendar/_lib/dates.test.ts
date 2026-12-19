import { describe, expect, it } from "vitest";
import { addDays } from "@/lib/time/dates";
import { addMonths, monthGrid, startOfWeek, weekDays } from "./dates";

describe("calendar days", () => {
  it("move across month and year ends, and across a change of the clocks", () => {
    expect(addDays("2026-12-31", 1)).toBe("2027-01-01");
    expect(addDays("2026-03-01", -1)).toBe("2026-02-28");
    expect(addDays("2026-03-28", 2)).toBe("2026-03-30");
    expect(addMonths("2026-12-15", 1)).toBe("2027-01-01");
    expect(addMonths("2026-01-31", -1)).toBe("2025-12-01");
  });

  it("start weeks on Monday", () => {
    expect(startOfWeek("2026-11-01")).toBe("2026-10-26");
    expect(startOfWeek("2026-11-02")).toBe("2026-11-02");
    expect(weekDays("2026-11-04")).toEqual([
      "2026-11-02",
      "2026-11-03",
      "2026-11-04",
      "2026-11-05",
      "2026-11-06",
      "2026-11-07",
      "2026-11-08",
    ]);
  });

  it("lay a month out as six full weeks that hold every one of its days", () => {
    const grid = monthGrid("2026-11-18");
    expect(grid.days).toHaveLength(42);
    expect(grid.from).toBe("2026-10-26");
    expect(grid.days).toContain("2026-11-01");
    expect(grid.days).toContain("2026-11-30");
    expect(grid.to).toBe("2026-12-06");
  });
});
