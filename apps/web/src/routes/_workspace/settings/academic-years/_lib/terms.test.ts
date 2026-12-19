import { describe, expect, it } from "vitest";

import { nextTerm } from "./terms";

const year = { startDate: "2026-04-01", endDate: "2027-03-31" };

describe("the next term to offer", () => {
  it("is three months from the start of the year when there are none", () => {
    expect(nextTerm(year, [])).toEqual({
      name: "Term 1",
      startDate: "2026-04-01",
      endDate: "2026-06-30",
    });
  });

  it("starts the day after the last one ends", () => {
    expect(nextTerm(year, [{ endDate: "2026-06-30" }])).toEqual({
      name: "Term 2",
      startDate: "2026-07-01",
      endDate: "2026-09-30",
    });
  });

  it("goes by the latest end, whatever order they are listed in", () => {
    const next = nextTerm(year, [{ endDate: "2026-09-30" }, { endDate: "2026-06-30" }]);
    expect(next?.startDate).toBe("2026-10-01");
    expect(next?.name).toBe("Term 3");
  });

  it("stops at the end of the year", () => {
    expect(nextTerm(year, [{ endDate: "2027-01-31" }])).toEqual({
      name: "Term 2",
      startDate: "2027-02-01",
      endDate: "2027-03-31",
    });
  });

  it("is nothing when the year is already filled", () => {
    expect(nextTerm(year, [{ endDate: "2027-03-31" }])).toBeNull();
  });

  it("keeps to the last day of a short month", () => {
    expect(nextTerm({ startDate: "2026-11-30", endDate: "2027-12-31" }, [])?.endDate).toBe(
      "2027-02-27",
    );
  });

  it("copes with a leap year", () => {
    expect(nextTerm({ startDate: "2027-11-30", endDate: "2028-12-31" }, [])?.endDate).toBe(
      "2028-02-28",
    );
  });
});
