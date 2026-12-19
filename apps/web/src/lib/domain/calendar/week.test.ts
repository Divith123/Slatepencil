import { describe, expect, it } from "vitest";

import {
  ALL_WEEKDAYS,
  daysOfMask,
  maskOfDays,
  onWeekdays,
  weekdayOf,
  weekdaysLabel,
} from "./week.js";

// 2026-11-02 is a Monday, 2026-11-07 a Saturday, 2026-11-08 a Sunday.
const MON = "2026-11-02";
const SAT = "2026-11-07";
const SUN = "2026-11-08";
const WEEKDAYS = 0b0111110;

describe("the days of the week", () => {
  it("counts Sunday as 0 and Saturday as 6", () => {
    expect(weekdayOf(MON)).toBe(1);
    expect(weekdayOf(SAT)).toBe(6);
    expect(weekdayOf(SUN)).toBe(0);
  });

  it("names a mask of days in words", () => {
    expect(weekdaysLabel(null)).toBe("Every day");
    expect(weekdaysLabel(ALL_WEEKDAYS)).toBe("Every day");
    expect(weekdaysLabel(WEEKDAYS)).toBe("Mon to Fri");
    expect(weekdaysLabel(0b1000001)).toBe("Sun and Sat");
    expect(weekdaysLabel(0b0010101)).toBe("Sun, Tue, Thu");
    expect(weekdaysLabel(0)).toBe("No day");
  });
});

describe("choosing days of the week", () => {
  it("turns days into a mask and back, whichever order they are chosen in", () => {
    expect(maskOfDays([1, 2, 3, 4, 5])).toBe(WEEKDAYS);
    expect(maskOfDays([5, 1, 3, 2, 4])).toBe(WEEKDAYS);
    expect(daysOfMask(WEEKDAYS)).toEqual([1, 2, 3, 4, 5]);
    expect(daysOfMask(maskOfDays([0, 6]))).toEqual([6, 0]);
  });

  it("counts every day, or none, as no limit", () => {
    expect(maskOfDays([0, 1, 2, 3, 4, 5, 6])).toBeNull();
    expect(maskOfDays([])).toBeNull();
    expect(daysOfMask(null)).toEqual([1, 2, 3, 4, 5, 6, 0]);
  });
});

describe("whether a day is on the mask", () => {
  it("says yes to every day when there is no mask", () => {
    for (const day of [MON, SAT, SUN]) expect(onWeekdays(null, day)).toBe(true);
  });

  it("says yes to the days the mask names and no to the rest", () => {
    expect(onWeekdays(WEEKDAYS, MON)).toBe(true);
    expect(onWeekdays(WEEKDAYS, SAT)).toBe(false);
    expect(onWeekdays(WEEKDAYS, SUN)).toBe(false);
    expect(onWeekdays(maskOfDays([0]), SUN)).toBe(true);
  });
});
