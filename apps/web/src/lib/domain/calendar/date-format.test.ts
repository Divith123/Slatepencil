import { describe, expect, it } from "vitest";
import {
  DATE_FORMATS,
  dateOrder,
  formatDateAs,
  isDateFormat,
  readDateFormat,
} from "./date-format.js";

describe("a date written in the institution's format", () => {
  it.each([
    ["DD/MM/YYYY", "05/03/2014"],
    ["MM/DD/YYYY", "03/05/2014"],
    ["YYYY-MM-DD", "2014-03-05"],
    ["DD-MM-YYYY", "05-03-2014"],
    ["YYYY/MM/DD", "2014/03/05"],
    ["D/M/YY", "5/3/14"],
  ] as const)("%s writes 5 March 2014 as %s", (format, written) => {
    expect(formatDateAs("2014-03-05", format)).toBe(written);
    expect(formatDateAs("2014-03-05T10:00:00Z", format)).toBe(written);
  });

  it("writes day first by default, and nothing for what is not a date", () => {
    expect(formatDateAs("2014-03-05")).toBe("05/03/2014");
    expect(formatDateAs(null)).toBe("");
    expect(formatDateAs("March 5")).toBe("");
  });

  it("reads only a known format, and falls back to the default", () => {
    for (const format of DATE_FORMATS) expect(isDateFormat(format)).toBe(true);
    expect(isDateFormat("DD.MM.YYYY")).toBe(false);
    expect(readDateFormat("YYYY-MM-DD")).toBe("YYYY-MM-DD");
    expect(readDateFormat(undefined)).toBe("DD/MM/YYYY");
    expect(readDateFormat("<script>")).toBe("DD/MM/YYYY");
  });

  it("tells a date field which part comes first", () => {
    expect(dateOrder("DD-MM-YYYY")).toBe("day-first");
    expect(dateOrder("D/M/YY")).toBe("day-first");
    expect(dateOrder("MM/DD/YYYY")).toBe("month-first");
    expect(dateOrder("YYYY/MM/DD")).toBe("year-first");
  });
});
