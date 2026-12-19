/**
 * The calendar as it crosses the API. The school's own entries (holidays, events, meetings) are
 * written in Calendar; terms, exam papers, fee due dates and tasks are read from the records that
 * own them and shown beside them, never copied, so a date has one place to be changed.
 */

/** What an entry the school writes is. */
export type CalendarEntryType = "holiday" | "exam" | "event" | "vacation" | "meeting" | "closure";

/** Who an entry is for. Holidays, vacations and closures are always for everyone. */
export type CalendarAudience = "everyone" | "staff";

/** Where an item on the calendar comes from: the school's own entries, or another module. */
export type CalendarLayer = "school" | "terms" | "exams" | "fees" | "tasks";

/** Entry types that close the school: they mark days off and are for everyone. */
export const DAY_OFF_TYPES: readonly CalendarEntryType[] = ["holiday", "vacation", "closure"];

/** One item on the calendar. Dates and times are wall-clock values in the institution's time zone. */
export interface CalendarItemDto {
  /** Unique across layers: `school:<id>`, `exams:<paperId>` and so on. */
  key: string;
  layer: CalendarLayer;
  /** The school entry's own type; for other layers, the closest one (exams read as `exam`). */
  type: CalendarEntryType;
  title: string;
  /** `YYYY-MM-DD`, inclusive. */
  startDate: string;
  endDate: string;
  /** `HH:MM`, or null when it lasts all day. */
  startTime: string | null;
  endTime: string | null;
  location: string;
  audience: CalendarAudience;
  description: string;
  /** The page that owns the item, for opening it; null for a school entry, edited in Calendar. */
  href: string | null;
  /** A short second line: the class of an exam, the amount of a fee, the record of a task. */
  detail: string;
  /** Only for school entries the person asking may change. */
  canEdit: boolean;
}

/** A school entry as it is read back for editing. */
export interface CalendarEntryDto {
  id: string;
  academicYearId: string;
  type: CalendarEntryType;
  title: string;
  startDate: string;
  endDate: string;
  startTime: string | null;
  endTime: string | null;
  location: string;
  audience: CalendarAudience;
  description: string;
  createdByName: string;
}

/** What `GET calendar` returns for a range of days. */
export interface CalendarRangeDto {
  from: string;
  to: string;
  /** Today on the institution's calendar. */
  today: string;
  items: CalendarItemDto[];
  /** The layers the person asking may see, so the screen offers no switch for the rest. */
  layers: CalendarLayer[];
  /** Whether they may add and change school entries. */
  canEdit: boolean;
  /** The academic years the range touches, so a new entry lands in the right one. */
  years: { id: string; name: string; startDate: string; endDate: string; editable: boolean }[];
}

/** Whether an entry type closes the school. */
export const isDayOff = (type: CalendarEntryType): boolean => DAY_OFF_TYPES.includes(type);

/** Whether an item falls on a day, `YYYY-MM-DD`. */
export const coversDay = (item: Pick<CalendarItemDto, "startDate" | "endDate">, day: string) =>
  item.startDate <= day && day <= item.endDate;

/**
 * Orders items within a day: all-day ones first, then by start time, then by title. Days off lead,
 * so a holiday is the first thing anyone sees on its day.
 */
export function compareItems(a: CalendarItemDto, b: CalendarItemDto): number {
  const off = Number(isDayOff(b.type)) - Number(isDayOff(a.type));
  if (off !== 0) return off;
  const timed = Number(a.startTime !== null) - Number(b.startTime !== null);
  if (timed !== 0) return timed;
  const time = (a.startTime ?? "").localeCompare(b.startTime ?? "");
  return time !== 0 ? time : a.title.localeCompare(b.title);
}

const ISO_DAY = /^\d{4}-\d{2}-\d{2}$/;

/** Whether text names a real calendar day written `YYYY-MM-DD`: 2026-02-29 and 2026-13-01 are not. */
export function isDay(value: string): boolean {
  if (!ISO_DAY.test(value)) return false;
  const time = Date.parse(`${value}T00:00:00Z`);
  return !Number.isNaN(time) && new Date(time).toISOString().startsWith(value);
}
