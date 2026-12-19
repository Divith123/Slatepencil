import { describe, expect, test } from "vitest";
import {
  addDays,
  daysBetween,
  formatBirthday,
  formatDay,
  formatFormDate,
  formatLakh,
  formatLongDay,
  greeting,
  formatMoney,
  formatShortDate,
  formatTime,
  toIso,
} from "./format";

describe("toIso", () => {
  test("writes a device-local calendar date as YYYY-MM-DD", () => {
    expect(toIso(new Date(2026, 9, 10))).toBe("2026-10-10");
    expect(toIso(new Date(2026, 0, 5))).toBe("2026-01-05");
  });
});

describe("formatFormDate", () => {
  test("writes 2005-09-12 as the sign-up form's 9/12/2005", () => {
    expect(formatFormDate("2005-09-12")).toBe("9/12/2005");
  });
});

describe("addDays", () => {
  test("crosses month and year boundaries", () => {
    expect(addDays("2026-10-31", 1)).toBe("2026-11-01");
    expect(addDays("2026-12-31", 1)).toBe("2027-01-01");
    expect(addDays("2026-03-01", -1)).toBe("2026-02-28");
  });
});

describe("formatShortDate and formatDay", () => {
  test("2026-10-10 is a Saturday", () => {
    expect(formatShortDate("2026-10-10")).toBe("10 Oct");
    expect(formatDay("2026-10-10")).toBe("Sat, 10 Oct");
  });
});

describe("formatBirthday", () => {
  test("writes 2014-03-05 the way the web app does", () => {
    expect(formatBirthday("2014-03-05")).toBe("05/03/2014");
  });
});

describe("formatMoney", () => {
  test("formats rupees without fraction digits", () => {
    expect(formatMoney(1500, "INR")).toBe("₹1,500");
  });
});

describe("formatTime and formatLongDay", () => {
  test("write the 24-hour time and the weekday with the day and month", () => {
    const moment = new Date(2026, 10, 4, 15, 40);
    expect(formatTime(moment)).toBe("15:40");
    expect(formatLongDay(moment)).toBe("Wednesday, 4 November");
  });
});

describe("daysBetween", () => {
  test("counts calendar days in either direction", () => {
    expect(daysBetween("2026-11-04", "2026-11-09")).toBe(5);
    expect(daysBetween("2026-11-04", "2026-11-02")).toBe(-2);
    expect(daysBetween("2026-11-04", "2026-11-04")).toBe(0);
  });
});

describe("greeting", () => {
  test("follows the hour of the day", () => {
    expect(greeting(new Date(2026, 10, 4, 8))).toBe("Good morning");
    expect(greeting(new Date(2026, 10, 4, 12))).toBe("Good afternoon");
    expect(greeting(new Date(2026, 10, 4, 17))).toBe("Good evening");
  });
});

describe("formatLakh", () => {
  test("writes amounts in K, L and Cr", () => {
    expect(formatLakh(1_441_000)).toBe("14.4 L");
    expect(formatLakh(372_000)).toBe("3.7 L");
    expect(formatLakh(25_000_000)).toBe("2.5 Cr");
    expect(formatLakh(4_500)).toBe("4.5 K");
    expect(formatLakh(800)).toBe("800");
  });
});
