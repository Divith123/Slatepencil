import { IMask } from "react-imask";

/** Order of day, month and year in typed and displayed dates. */
export type DateFormat = "month-first" | "day-first" | "year-first";

/** 12- or 24-hour clock for typed and displayed times. */
export type TimeFormat = "24h" | "12h";

export const MIN_DATE = new Date(1900, 0, 1);
export const MAX_DATE = new Date(2100, 11, 31);

const DATE_MASKS: Record<DateFormat, string> = {
  "month-first": "m`/d`/Y`",
  "day-first": "d`/m`/Y`",
  "year-first": "Y`-m`-d`",
};

const DATE_PATTERNS: Record<DateFormat, string> = {
  "month-first": "MM/dd/yyyy",
  "day-first": "dd/MM/yyyy",
  "year-first": "yyyy-MM-dd",
};

const TIME_MASKS: Record<TimeFormat, string> = {
  "24h": "HH`:mm`",
  "12h": "HH`:mm` `aa",
};

const TIME_PATTERNS: Record<TimeFormat, string> = {
  "24h": "HH:mm",
  "12h": "hh:mm aa",
};

export const DATE_BLOCKS = {
  YYYY: { mask: IMask.MaskedRange, from: MIN_DATE.getFullYear(), to: MAX_DATE.getFullYear() },
  MM: { mask: IMask.MaskedRange, from: 1, to: 12 },
  DD: { mask: IMask.MaskedRange, from: 1, to: 31 },
};

export const getTimeBlocks = (timeFormat: TimeFormat) => {
  const isHour12 = timeFormat === "12h";
  return {
    HH: {
      mask: IMask.MaskedRange,
      from: isHour12 ? 1 : 0,
      to: isHour12 ? 12 : 23,
      maxLength: 2,
    },
    mm: { mask: IMask.MaskedRange, from: 0, to: 59, maxLength: 2 },
    aa: {
      mask: IMask.MaskedEnum,
      enum: ["AM", "PM"],
      prepareChar: (value: string) => value.toUpperCase(),
    },
  };
};

export const getDateMask = (dateFormat: DateFormat): string => DATE_MASKS[dateFormat];
export const getDatePattern = (dateFormat: DateFormat): string => DATE_PATTERNS[dateFormat];
export const getTimeMask = (timeFormat: TimeFormat): string => TIME_MASKS[timeFormat];
const getTimePattern = (timeFormat: TimeFormat): string => TIME_PATTERNS[timeFormat];
export const getDateTimeMask = (dateFormat: DateFormat, timeFormat: TimeFormat): string =>
  `${getDateMask(dateFormat)} ${getTimeMask(timeFormat)}`;
export const getDateTimePattern = (dateFormat: DateFormat, timeFormat: TimeFormat): string =>
  `${getDatePattern(dateFormat)} ${getTimePattern(timeFormat)}`;

/** Names of the twelve months in a locale, January first. */
export const getMonthOptions = (locale?: string): { label: string; value: number }[] => {
  const monthName = new Intl.DateTimeFormat(locale ?? "en-US", { month: "long" });
  return Array.from({ length: 12 }, (_, index) => ({
    label: monthName.format(new Date(2000, index, 1)),
    value: index + 1,
  }));
};

/** Years offered by the calendar header: the next 50 and the 149 before. */
export const getYearOptions = (): { label: string; value: number }[] =>
  Array.from({ length: 200 }, (_, index) => {
    const year = new Date().getFullYear() + 50 - index;
    return { label: String(year), value: year };
  });

export const toISODate = (date: Date): string =>
  `${String(date.getFullYear()).padStart(4, "0")}-${String(date.getMonth() + 1).padStart(2, "0")}-${String(date.getDate()).padStart(2, "0")}`;

export const fromISODate = (value: string): Date | null => {
  const match = /^(\d{4})-(\d{2})-(\d{2})$/.exec(value);
  if (!match) return null;
  const date = new Date(Number(match[1]), Number(match[2]) - 1, Number(match[3]));
  return Number.isNaN(date.getTime()) ? null : date;
};

export type TimeParts = { hour: number; minute: number };

/** `HH:mm` (24-hour, the value format) from hour and minute. */
export const toTimeValue = ({ hour, minute }: TimeParts): string =>
  `${String(hour).padStart(2, "0")}:${String(minute).padStart(2, "0")}`;

/** Hour and minute from a 24-hour `HH:mm` value, or null when it is not one. */
export const fromTimeValue = (value: string): TimeParts | null => {
  const match = /^(\d{1,2}):(\d{2})$/.exec(value.trim());
  if (!match) return null;
  const hour = Number(match[1]);
  const minute = Number(match[2]);
  return hour <= 23 && minute <= 59 ? { hour, minute } : null;
};

/** Hour and minute formatted for display in the clock the user chose. */
export const formatTime = ({ hour, minute }: TimeParts, timeFormat: TimeFormat): string => {
  const mm = String(minute).padStart(2, "0");
  if (timeFormat === "12h") {
    return `${String(hour % 12 || 12).padStart(2, "0")}:${mm} ${hour >= 12 ? "PM" : "AM"}`;
  }
  return `${String(hour).padStart(2, "0")}:${mm}`;
};

/** Hour and minute from text typed in the chosen clock, or null when incomplete or invalid. */
export const parseTime = (text: string, timeFormat: TimeFormat): TimeParts | null => {
  if (timeFormat === "12h") {
    const match = /^(\d{1,2}):(\d{2})\s*(AM|PM)$/i.exec(text.trim());
    if (!match) return null;
    const hours = Number(match[1]);
    const minute = Number(match[2]);
    if (hours < 1 || hours > 12 || minute > 59) return null;
    return { hour: (hours % 12) + (match[3]?.toUpperCase() === "PM" ? 12 : 0), minute };
  }
  return fromTimeValue(text);
};
