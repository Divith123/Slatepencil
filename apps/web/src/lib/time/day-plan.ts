/**
 * What a working day usually looks like for each kind of institution: when it starts and ends,
 * how many lessons, how long each is and where the break falls. These are only where things start
 * from; the person changes them, and once they have said when their day runs, that wins.
 */
export interface DayProfile {
  /** `HH:mm`, 24-hour. */
  start: string;
  end: string;
  lessons: number;
  lessonMinutes: number;
  /** The lesson the break comes after; null for a day short enough not to have one. */
  breakAfter: number | null;
  breakMinutes: number;
}

const profile = (
  start: string,
  end: string,
  lessons: number,
  lessonMinutes: number,
  breakAfter: number | null,
  breakMinutes = 20,
): DayProfile => ({ start, end, lessons, lessonMinutes, breakAfter, breakMinutes });

const BY_KIND: Record<string, DayProfile> = {
  k12: profile("08:30", "15:00", 8, 40, 4),
  primary: profile("08:30", "14:30", 7, 35, 3),
  secondary: profile("08:30", "15:00", 8, 40, 4),
  preschool: profile("09:00", "12:30", 4, 45, 2),
  special: profile("09:00", "14:30", 6, 35, 3),
  religious: profile("08:00", "14:30", 7, 40, 4),
  "degree-college": profile("09:00", "15:00", 6, 50, 3, 40),
  "junior-college": profile("08:30", "14:30", 6, 45, 3, 30),
  "community-college": profile("09:00", "15:30", 6, 55, 3, 45),
  polytechnic: profile("09:00", "16:00", 7, 50, 4, 45),
  university: profile("09:00", "17:00", 8, 55, 4, 60),
  "affiliating-university": profile("09:00", "17:00", 8, 55, 4, 60),
  "open-university": profile("10:00", "14:00", 4, 90, 2, 30),
  coaching: profile("16:00", "20:00", 3, 90, null),
  skills: profile("09:30", "14:00", 4, 90, 2, 30),
  language: profile("17:30", "20:30", 3, 60, null),
  "arts-academy": profile("16:00", "18:30", 3, 60, null),
  "sports-academy": profile("16:00", "18:30", 3, 60, null),
  other: profile("09:00", "16:00", 6, 60, 3, 30),
};

/** Where school starts in places that differ from the usual half past eight. */
const SCHOOL_START: Record<string, string> = { US: "08:00", GB: "08:45", SG: "07:30", AU: "08:50" };

const minutesOf = (time: string): number => {
  const match = /^(\d{1,2}):(\d{2})$/.exec(time);
  return match ? Number(match[1]) * 60 + Number(match[2]) : Number.NaN;
};

const clock = (minutes: number): string =>
  `${String(Math.floor(minutes / 60) % 24).padStart(2, "0")}:${String(minutes % 60).padStart(2, "0")}`;

/** The usual day for a kind of institution; an unknown kind gets the all-round one. */
export function usualDay(type: string | null, kind: string, country: string): DayProfile {
  const usual = BY_KIND[kind] ?? BY_KIND.other!;
  const start = type === "school" ? SCHOOL_START[country.toUpperCase()] : undefined;
  if (!start) return usual;
  // The whole day moves with its start, so a later start is not also a shorter day.
  const shift = minutesOf(start) - minutesOf(usual.start);
  return { ...usual, start, end: clock(minutesOf(usual.end) + shift) };
}

/** The hours to suggest for an institution that has not said when its day runs. */
export function usualHours(
  type: string | null,
  kind: string,
  country: string,
): { startTime: string; endTime: string } {
  const day = usualDay(type, kind, country);
  return { startTime: day.start, endTime: day.end };
}

/** What the timetable's day-setup form starts from. */
export interface DayPlanStart {
  start: string;
  lessons: number;
  lessonMinutes: number;
  breakAfter: number | null;
  breakMinutes: number;
}

/**
 * The day to propose when setting up the timetable: it starts when the institution says its day
 * starts, and holds as many of the usual lessons as fit before it ends. A day too short for a
 * break has none. If the hours make no sense, the usual day is proposed as it is.
 */
export function proposedDay(
  type: string | null,
  kind: string,
  country: string,
  hours?: { startTime?: string | null; endTime?: string | null },
): DayPlanStart {
  const usual = usualDay(type, kind, country);
  const start = minutesOf(hours?.startTime ?? "");
  const end = minutesOf(hours?.endTime ?? "");
  if (Number.isNaN(start) || Number.isNaN(end) || end <= start) {
    return {
      start: usual.start,
      lessons: usual.lessons,
      lessonMinutes: usual.lessonMinutes,
      breakAfter: usual.breakAfter,
      breakMinutes: usual.breakMinutes,
    };
  }
  const span = end - start;
  const withBreak = usual.breakAfter !== null;
  const room = Math.floor((span - (withBreak ? usual.breakMinutes : 0)) / usual.lessonMinutes);
  const lessons = Math.max(1, Math.min(usual.lessons, room));
  // A break needs a lesson on each side of it.
  const breakAfter = withBreak && lessons > 1 ? Math.min(usual.breakAfter ?? 1, lessons - 1) : null;
  return {
    start: clock(start),
    lessons,
    lessonMinutes: usual.lessonMinutes,
    breakAfter,
    breakMinutes: usual.breakMinutes,
  };
}
