import { describe, expect, it } from "vitest";
import {
  addDays,
  formatBytes,
  formatDay,
  formatDayShort,
  monthLabel,
  nowIn,
  formatLongDate,
  formatShortDate,
  relativeTime,
  shiftMonth,
  spanLabel,
  weekdayOf,
} from "./dates";

describe("addDays", () => {
  it("steps over month and year ends", () => {
    expect(addDays("2026-10-31", 1)).toBe("2026-11-01");
    expect(addDays("2026-01-01", -1)).toBe("2025-12-31");
  });
});

describe("nowIn", () => {
  const moment = new Date("2026-10-26T20:30:00Z");

  it("reads the date and hour in the institution's zone, not the server's", () => {
    expect(nowIn("Asia/Kolkata", moment)).toEqual({ today: "2026-10-27", hour: 2 });
    expect(nowIn("America/New_York", moment)).toEqual({ today: "2026-10-26", hour: 16 });
  });

  it("falls back to UTC for a zone the runtime does not know", () => {
    expect(nowIn("Not/AZone", moment)).toEqual({ today: "2026-10-26", hour: 20 });
  });
});

describe("formatDay", () => {
  it("writes a day for a person", () => {
    expect(formatDay("2026-10-10")).toBe("10 Oct 2026");
    expect(formatDay("2026-01-05")).toBe("5 Jan 2026");
  });

  it("leaves what it cannot read alone", () => {
    expect(formatDay("soon")).toBe("soon");
    expect(formatDay("")).toBe("");
  });
});

describe("monthLabel", () => {
  it("names the month", () => {
    expect(monthLabel("2026-10")).toBe("October 2026");
    expect(monthLabel("2026-01")).toBe("January 2026");
  });
});

describe("shiftMonth", () => {
  it("moves across year ends", () => {
    expect(shiftMonth("2026-01", -1)).toBe("2025-12");
    expect(shiftMonth("2026-12", 1)).toBe("2027-01");
    expect(shiftMonth("2026-10", 0)).toBe("2026-10");
    expect(shiftMonth("2026-10", -13)).toBe("2025-09");
  });
});

describe("weekdayOf", () => {
  it("gives the day of the week", () => {
    expect(weekdayOf("2026-10-10")).toBe("Sat");
    expect(weekdayOf("2026-10-12")).toBe("Mon");
    expect(weekdayOf("nope")).toBe("");
  });
});

describe("formatDayShort", () => {
  const now = new Date("2026-10-10T08:00:00Z");
  it("leaves the year out of this one's dates", () => {
    expect(formatDayShort("2026-10-17", now)).toBe("Sat 17 Oct");
  });
  it("keeps it for any other year", () => {
    expect(formatDayShort("2025-12-31", now)).toBe("Wed 31 Dec 2025");
  });
  it("leaves what it cannot read alone", () => {
    expect(formatDayShort("soon", now)).toBe("soon");
  });
});

describe("relativeTime", () => {
  const now = new Date("2026-10-10T12:00:00Z").getTime();
  const ago = (seconds: number) => new Date(now - seconds * 1000).toISOString();
  it("says just now for the last moments", () => {
    expect(relativeTime(ago(10), now)).toBe("just now");
    expect(relativeTime(ago(-20), now)).toBe("just now");
  });
  it("counts minutes, hours, days, weeks and months back", () => {
    expect(relativeTime(ago(5 * 60), now)).toBe("5 minutes ago");
    expect(relativeTime(ago(3 * 3600), now)).toBe("3 hours ago");
    expect(relativeTime(ago(24 * 3600), now)).toBe("yesterday");
    expect(relativeTime(ago(3 * 24 * 3600), now)).toBe("3 days ago");
    expect(relativeTime(ago(21 * 24 * 3600), now)).toBe("3 weeks ago");
    expect(relativeTime(ago(70 * 24 * 3600), now)).toBe("2 months ago");
  });
  it("counts forward as well", () => {
    expect(relativeTime(ago(-2 * 3600), now)).toBe("in 2 hours");
  });
  it("is empty for what is not a moment", () => {
    expect(relativeTime("soon", now)).toBe("");
  });
});

describe("formatBytes", () => {
  it("reads sizes the way people do", () => {
    expect(formatBytes(0)).toBe("0 B");
    expect(formatBytes(1023)).toBe("1023 B");
    expect(formatBytes(1536)).toBe("1.5 KB");
    expect(formatBytes(150 * 1024)).toBe("150 KB");
    expect(formatBytes(5 * 1024 * 1024)).toBe("5 MB");
    expect(formatBytes(10 * 1024 * 1024 + 1)).toBe("10 MB");
  });
});

describe("formatLongDate", () => {
  it("writes the weekday and the whole date", () => {
    expect(formatLongDate("2026-10-10")).toBe("Saturday, 10 October 2026");
  });
  it("hands back what it cannot read", () => {
    expect(formatLongDate("nope")).toBe("nope");
  });
});

describe("formatShortDate", () => {
  const today = "2026-10-10";
  it("names today and yesterday", () => {
    expect(formatShortDate("2026-10-10", today)).toBe("Today");
    expect(formatShortDate("2026-10-09", today)).toBe("Yesterday");
  });
  it("shortens every other day", () => {
    expect(formatShortDate("2026-10-05", today)).toBe("Mon 5 Oct");
  });
  it("finds yesterday across a month", () => {
    expect(formatShortDate("2026-09-30", "2026-10-01")).toBe("Yesterday");
  });
});

describe("spanLabel", () => {
  it("names a single day or a span", () => {
    expect(spanLabel("2026-11-12", "2026-11-12")).toBe("12 Nov");
    expect(spanLabel("2026-12-21", "2027-01-01")).toBe("21 Dec to 1 Jan");
  });
});
