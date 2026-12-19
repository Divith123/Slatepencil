import { addDays } from "@/lib/time/dates";

/**
 * Calendar arithmetic on plain `YYYY-MM-DD` days. Days never pass through a time zone: a day is
 * a day in the institution's calendar, so the grid cannot shift by one when the clocks change.
 */

const toUtc = (day: string) => {
  const [year, month, date] = day.split("-").map(Number) as [number, number, number];
  return new Date(Date.UTC(year, month - 1, date));
};

const fromUtc = (moment: Date) => moment.toISOString().slice(0, 10);

/** The first of the month `count` months after the month of `day`. */
export function addMonths(day: string, count: number): string {
  const moment = toUtc(day);
  return fromUtc(new Date(Date.UTC(moment.getUTCFullYear(), moment.getUTCMonth() + count, 1)));
}

export const startOfMonth = (day: string) => `${day.slice(0, 7)}-01`;

/** The Monday on or before a day: weeks start on Monday, as every date picker in Slatepencil does. */
export function startOfWeek(day: string): string {
  const weekday = (toUtc(day).getUTCDay() + 6) % 7;
  return addDays(day, -weekday);
}

/** The six weeks a month grid shows: from the Monday on or before the 1st, 42 days. */
export function monthGrid(day: string): { from: string; to: string; days: string[] } {
  const from = startOfWeek(startOfMonth(day));
  const days = Array.from({ length: 42 }, (_, index) => addDays(from, index));
  return { from, to: days[41] as string, days };
}

/** The seven days of the week that holds a day, Monday first. */
export function weekDays(day: string): string[] {
  const from = startOfWeek(day);
  return Array.from({ length: 7 }, (_, index) => addDays(from, index));
}

const MONTH = new Intl.DateTimeFormat("en-GB", { month: "long", year: "numeric", timeZone: "UTC" });
const WEEKDAY = new Intl.DateTimeFormat("en-GB", { weekday: "short", timeZone: "UTC" });
const LONG_DAY = new Intl.DateTimeFormat("en-GB", {
  weekday: "long",
  day: "numeric",
  month: "long",
  timeZone: "UTC",
});
export const monthTitle = (day: string) => MONTH.format(toUtc(day));
export const weekdayName = (day: string) => WEEKDAY.format(toUtc(day));
export const longDay = (day: string) => LONG_DAY.format(toUtc(day));
