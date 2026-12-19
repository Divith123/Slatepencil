/**
 * When something holds: the days, the weekdays and the hours it covers. Days are `YYYY-MM-DD` and
 * times `HH:MM` at the institution, so comparing them as text compares them in order. Nothing here
 * reads a clock: every rule is given the moment it is asked about.
 */

import { isDay } from "./calendar.js";
import { ALL_WEEKDAYS, onWeekdays, weekdaysLabel } from "./week.js";

/** The moment a rule is asked about, at the institution. */
export interface Moment {
  day: string;
  time: string;
}

/**
 * When a permission or a pass holds. A field left empty does not limit: no `validFrom` means since
 * always, no `weekdays` means every day, no `fromTime` means from the start of the day. The
 * times are a half-open span: `fromTime` is in, `untilTime` is out, so "until 15:00" is not yet
 * 15:00.
 */
export interface TimeWindow {
  validFrom: string | null;
  validUntil: string | null;
  weekdays: number | null;
  fromTime: string | null;
  untilTime: string | null;
}

const TIME = /^([01]\d|2[0-3]):[0-5]\d$/;

const isClock = (value: string): boolean => TIME.test(value);

/** Whether a window covers a moment. */
export function coversMoment(window: TimeWindow, now: Moment): boolean {
  if (window.validFrom !== null && now.day < window.validFrom) return false;
  if (window.validUntil !== null && now.day > window.validUntil) return false;
  if (!onWeekdays(window.weekdays, now.day)) return false;
  if (window.fromTime !== null && now.time < window.fromTime) return false;
  if (window.untilTime !== null && now.time >= window.untilTime) return false;
  return true;
}

/** What a window says in a line: "Mon to Fri, 14:00 to 15:30, until 30 Nov 2026". Empty when it limits nothing. */
export function describeWindow(window: TimeWindow, formatDay: (day: string) => string): string {
  const parts: string[] = [];
  if (window.weekdays !== null && window.weekdays !== ALL_WEEKDAYS) {
    parts.push(weekdaysLabel(window.weekdays));
  }
  if (window.fromTime !== null && window.untilTime !== null) {
    parts.push(`${window.fromTime} to ${window.untilTime}`);
  } else if (window.fromTime !== null) {
    parts.push(`from ${window.fromTime}`);
  } else if (window.untilTime !== null) {
    parts.push(`until ${window.untilTime}`);
  }
  if (window.validFrom !== null && window.validUntil !== null) {
    parts.push(`${formatDay(window.validFrom)} to ${formatDay(window.validUntil)}`);
  } else if (window.validFrom !== null) {
    parts.push(`from ${formatDay(window.validFrom)}`);
  } else if (window.validUntil !== null) {
    parts.push(`until ${formatDay(window.validUntil)}`);
  }
  return parts.join(", ");
}

/** Everything wrong with a window, one sentence each; empty when it can be saved. */
export function windowProblems(window: TimeWindow): string[] {
  const problems: string[] = [];
  const { validFrom, validUntil, weekdays, fromTime, untilTime } = window;
  if (validFrom !== null && !isDay(validFrom)) problems.push("Choose a real first day.");
  if (validUntil !== null && !isDay(validUntil)) problems.push("Choose a real last day.");
  if (
    validFrom !== null &&
    validUntil !== null &&
    isDay(validFrom) &&
    isDay(validUntil) &&
    validUntil < validFrom
  ) {
    problems.push("The last day cannot be before the first day.");
  }
  if (weekdays !== null && (weekdays < 1 || weekdays > ALL_WEEKDAYS)) {
    problems.push("Choose at least one day of the week.");
  }
  if (fromTime !== null && !isClock(fromTime)) problems.push("Use a time like 14:00.");
  if (untilTime !== null && !isClock(untilTime)) problems.push("Use a time like 15:30.");
  if (
    fromTime !== null &&
    untilTime !== null &&
    isClock(fromTime) &&
    isClock(untilTime) &&
    untilTime <= fromTime
  ) {
    problems.push("The end time must be after the start time.");
  }
  return problems;
}
