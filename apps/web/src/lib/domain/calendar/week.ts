/**
 * The days of a week as a mask, for anything that happens on some weekdays and not others: a
 * pickup permission, a menu item, a meal plan. Bit 0 is Sunday and bit 6 is Saturday, as
 * `Date#getUTCDay` counts, and no mask at all (null) means every day.
 */

/** Bit 0 is Sunday, bit 6 is Saturday, as `Date#getUTCDay` counts. */
export const ALL_WEEKDAYS = 0b1111111;
const DAY_NAMES = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"] as const;

/** 0 for Sunday to 6 for Saturday. */
export const weekdayOf = (day: string): number => new Date(`${day}T00:00:00Z`).getUTCDay();

/** Whether a day (`YYYY-MM-DD`) is one the mask names; no mask names every day. */
export const onWeekdays = (mask: number | null, day: string): boolean =>
  mask === null || (mask & (1 << weekdayOf(day))) !== 0;

/** The weekdays in the order a week is read, Monday first, each with its bit in a mask. */
export const WEEK: readonly { bit: number; short: string; long: string }[] = [
  { bit: 1, short: "Mon", long: "Monday" },
  { bit: 2, short: "Tue", long: "Tuesday" },
  { bit: 3, short: "Wed", long: "Wednesday" },
  { bit: 4, short: "Thu", long: "Thursday" },
  { bit: 5, short: "Fri", long: "Friday" },
  { bit: 6, short: "Sat", long: "Saturday" },
  { bit: 0, short: "Sun", long: "Sunday" },
];

/** The days a mask names, as the bit numbers `Date#getUTCDay` counts; null means every day. */
export function daysOfMask(mask: number | null): number[] {
  return WEEK.filter((day) => mask === null || (mask & (1 << day.bit)) !== 0).map((day) => day.bit);
}

/** A mask from the days chosen; every day, or none, is no limit at all (null). */
export function maskOfDays(days: readonly number[]): number | null {
  const mask = days.reduce((sum, day) => sum | (1 << day), 0);
  return mask === 0 || mask === ALL_WEEKDAYS ? null : mask;
}

/** "Mon to Fri", "Sat and Sun", "Mon, Wed, Fri": the days a mask names, in words. */
export function weekdaysLabel(mask: number | null): string {
  if (mask === null || mask === ALL_WEEKDAYS) return "Every day";
  const days = DAY_NAMES.filter((_, index) => (mask & (1 << index)) !== 0);
  if (days.length === 0) return "No day";
  const first = DAY_NAMES.indexOf(days[0] as (typeof DAY_NAMES)[number]);
  const consecutive =
    days.length >= 3 && days.every((_, index) => (mask & (1 << (first + index))) !== 0);
  if (consecutive) return `${days[0]} to ${days[days.length - 1]}`;
  if (days.length === 2) return `${days[0]} and ${days[1]}`;
  return days.join(", ");
}
