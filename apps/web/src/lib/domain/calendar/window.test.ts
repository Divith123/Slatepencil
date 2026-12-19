import { describe, expect, it } from "vitest";

import { maskOfDays } from "./week.js";
import { coversMoment, describeWindow, windowProblems, type TimeWindow } from "./window.js";

// 2026-11-02 is a Monday, 2026-11-07 a Saturday, 2026-11-08 a Sunday.
const MON = "2026-11-02";
const SAT = "2026-11-07";
const SUN = "2026-11-08";
const WEEKDAYS = 0b0111110;

const windowOf = (over: Partial<TimeWindow> = {}): TimeWindow => ({
  validFrom: null,
  validUntil: null,
  weekdays: null,
  fromTime: null,
  untilTime: null,
  ...over,
});

/** A day written as itself, for the sentences that take a day formatter. */
const asWritten = (value: string): string => value;

/** Whether a window covers a moment (Monday 14:30 unless said). */
const holds = (window: Partial<TimeWindow>, on = MON, time = "14:30"): boolean =>
  coversMoment(windowOf(window), { day: on, time });

describe("a permission and the day of the week", () => {
  it("agrees with the day of the week a date falls on", () => {
    for (const [day, name] of [
      [MON, 1],
      [SAT, 6],
      [SUN, 0],
    ] as const) {
      expect(coversMoment(windowOf({ weekdays: maskOfDays([name]) }), { day, time: "10:00" })).toBe(
        true,
      );
    }
    expect(coversMoment(windowOf({ weekdays: maskOfDays([1]) }), { day: SAT, time: "10:00" })).toBe(
      false,
    );
  });
});

describe("when a permission holds", () => {
  it("holds always when it limits nothing", () => {
    expect(holds({})).toBe(true);
  });

  it("holds from its first day to its last, both included", () => {
    const window = { validFrom: "2026-11-02", validUntil: "2026-11-04" };
    expect(holds(window, "2026-11-01")).toBe(false);
    expect(holds(window, "2026-11-02")).toBe(true);
    expect(holds(window, "2026-11-04")).toBe(true);
    expect(holds(window, "2026-11-05")).toBe(false);
  });

  it("holds only on its weekdays", () => {
    expect(holds({ weekdays: WEEKDAYS }, MON)).toBe(true);
    expect(holds({ weekdays: WEEKDAYS }, SAT)).toBe(false);
    expect(holds({ weekdays: WEEKDAYS }, SUN)).toBe(false);
    expect(holds({ weekdays: 0b1000001 }, SUN)).toBe(true);
  });

  it("holds from its start time and stops at its end time, which is already too late", () => {
    const window = { fromTime: "14:00", untilTime: "15:30" };
    expect(holds(window, MON, "13:59")).toBe(false);
    expect(holds(window, MON, "14:00")).toBe(true);
    expect(holds(window, MON, "15:29")).toBe(true);
    expect(holds(window, MON, "15:30")).toBe(false);
  });

  it("limits only the side it names", () => {
    expect(holds({ fromTime: "14:00" }, MON, "23:59")).toBe(true);
    expect(holds({ untilTime: "09:00" }, MON, "00:00")).toBe(true);
    expect(holds({ untilTime: "09:00" }, MON, "09:00")).toBe(false);
  });

  it("describes a window in a line, saying nothing when it limits nothing", () => {
    expect(describeWindow(windowOf(), asWritten)).toBe("");
    expect(
      describeWindow(
        windowOf({
          weekdays: WEEKDAYS,
          fromTime: "14:00",
          untilTime: "15:30",
          validUntil: "2026-11-30",
        }),
        asWritten,
      ),
    ).toBe("Mon to Fri, 14:00 to 15:30, until 2026-11-30");
  });
});

describe("what is wrong with a window", () => {
  it("finds nothing wrong with one that limits nothing, or limits sensibly", () => {
    expect(windowProblems(windowOf())).toEqual([]);
    expect(
      windowProblems(
        windowOf({
          validFrom: "2026-11-01",
          validUntil: "2026-11-30",
          weekdays: WEEKDAYS,
          fromTime: "08:00",
          untilTime: "17:00",
        }),
      ),
    ).toEqual([]);
  });

  it("names each thing that is wrong", () => {
    expect(windowProblems(windowOf({ validFrom: "2026-13-45" }))).toEqual([
      "Choose a real first day.",
    ]);
    expect(windowProblems(windowOf({ validUntil: "soon" }))).toEqual(["Choose a real last day."]);
    expect(windowProblems(windowOf({ validFrom: "2026-11-02", validUntil: "2026-11-01" }))).toEqual(
      ["The last day cannot be before the first day."],
    );
    expect(windowProblems(windowOf({ weekdays: 0 }))).toEqual([
      "Choose at least one day of the week.",
    ]);
    expect(windowProblems(windowOf({ weekdays: 128 }))).toEqual([
      "Choose at least one day of the week.",
    ]);
    expect(windowProblems(windowOf({ fromTime: "25:00" }))).toEqual(["Use a time like 14:00."]);
    expect(windowProblems(windowOf({ fromTime: "15:00", untilTime: "15:00" }))).toEqual([
      "The end time must be after the start time.",
    ]);
  });
});
