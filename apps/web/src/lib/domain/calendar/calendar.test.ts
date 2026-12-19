import { describe, expect, it } from "vitest";
import { compareItems, coversDay, isDay, isDayOff, type CalendarItemDto } from "./calendar.js";

const item = (over: Partial<CalendarItemDto>): CalendarItemDto => ({
  key: "school:1",
  layer: "school",
  type: "event",
  title: "Item",
  startDate: "2026-11-02",
  endDate: "2026-11-02",
  startTime: null,
  endTime: null,
  location: "",
  audience: "everyone",
  description: "",
  href: null,
  detail: "",
  canEdit: false,
  ...over,
});

describe("calendar items", () => {
  it("treat holidays, vacations and closures as days off, and nothing else", () => {
    expect(["holiday", "vacation", "closure"].every((type) => isDayOff(type as never))).toBe(true);
    expect(isDayOff("event")).toBe(false);
    expect(isDayOff("exam")).toBe(false);
  });

  it("cover every day from the first to the last, inclusive", () => {
    const week = item({ startDate: "2026-12-21", endDate: "2026-12-25" });
    expect(coversDay(week, "2026-12-21")).toBe(true);
    expect(coversDay(week, "2026-12-25")).toBe(true);
    expect(coversDay(week, "2026-12-26")).toBe(false);
  });

  it("put a day off first, then all-day items, then by time, then by title", () => {
    const sorted = [
      item({ key: "c", title: "Assembly", startTime: "09:00", endTime: "09:30" }),
      item({ key: "b", title: "Science fair" }),
      item({ key: "d", title: "Briefing", startTime: "08:00", endTime: "08:15" }),
      item({ key: "a", title: "Diwali", type: "holiday" }),
    ].toSorted(compareItems);
    expect(sorted.map((entry) => entry.key)).toEqual(["a", "b", "d", "c"]);
  });
});

describe("what counts as a day", () => {
  it("takes real calendar days only", () => {
    expect(isDay("2026-11-05")).toBe(true);
    expect(isDay("2028-02-29")).toBe(true);
    expect(isDay("2026-02-29")).toBe(false);
    expect(isDay("2026-13-01")).toBe(false);
    expect(isDay("5 Nov 2026")).toBe(false);
    expect(isDay("")).toBe(false);
  });
});
