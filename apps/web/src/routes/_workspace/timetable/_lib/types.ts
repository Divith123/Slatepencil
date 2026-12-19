export type DayId = "mon" | "tue" | "wed" | "thu" | "fri" | "sat" | "sun";

export const DAY_LABELS: Record<DayId, string> = {
  mon: "Monday",
  tue: "Tuesday",
  wed: "Wednesday",
  thu: "Thursday",
  fri: "Friday",
  sat: "Saturday",
  sun: "Sunday",
};

export const DAY_SHORT: Record<DayId, string> = {
  mon: "Mon",
  tue: "Tue",
  wed: "Wed",
  thu: "Thu",
  fri: "Fri",
  sat: "Sat",
  sun: "Sun",
};

export interface Period {
  id: string;
  name: string;
  /** `HH:MM`, 24-hour. */
  startTime: string;
  endTime: string;
  isBreak: boolean;
  lessons: number;
}

export interface Subject {
  id: string;
  name: string;
  code: string;
  lessons: number;
}

export interface Setup {
  days: DayId[];
  periods: Period[];
  subjects: Subject[];
}

export interface Person {
  id: string;
  name: string;
  image: string | null;
}

export interface Entry {
  id: string;
  day: DayId;
  periodId: string;
  subject: { id: string; name: string; code: string };
  teacher: Person | null;
  room: string;
}

export interface TeacherEntry {
  id: string;
  day: DayId;
  periodId: string;
  className: string;
  sectionName: string | null;
  subject: { id: string; name: string; code: string };
  room: string;
}

export interface Teacher extends Person {
  role: string;
  lessons: number;
}

/** One group of students with a timetable of its own: a section, or a class that has none. */
export interface Place {
  classId: string;
  className: string;
  sectionId: string | null;
  sectionName: string | null;
}

export interface Busy {
  teacherId: string;
  where: string;
}

/** A room in use by another group in the same period. */
export interface RoomInUse {
  room: string;
  where: string;
}

/** A room booked for two lessons at once, from before rooms were checked. */
export interface RoomClash {
  day: DayId;
  periodId: string;
  periodName: string;
  room: string;
  places: string[];
}

/** One lesson on a date, and who takes it if its teacher is away. */
export interface CoverLesson {
  classId: string;
  sectionId: string | null;
  place: string;
  periodId: string;
  subject: { id: string; name: string; code: string };
  teacher: Person | null;
  room: string;
  cover: { substitute: Person; reason: string; byName: string } | null;
}

export interface CoverDay {
  date: string;
  today: string;
  day: DayId;
  teaching: boolean;
  lessons: CoverLesson[];
  busy: { periodId: string; memberIds: string[] }[];
}

/** The key a lesson of a date is found by: its group and its period. */
export const lessonKey = (lesson: Pick<CoverLesson, "classId" | "sectionId" | "periodId">) =>
  `${lesson.classId}:${lesson.sectionId ?? ""}:${lesson.periodId}`;

/** "Class 5 · A", or just "Class 5" for a class with no sections. */
export const placeName = (place: Pick<Place, "className" | "sectionName">): string =>
  place.sectionName ? `${place.className} · ${place.sectionName}` : place.className;

/** `08:00` to `08:40`, as "08:00 – 08:40". */
export const timeRange = (period: Pick<Period, "startTime" | "endTime">): string =>
  `${period.startTime} – ${period.endTime}`;

/** The key a grid cell is found by. */
export const cellKey = (day: DayId, periodId: string): string => `${day}:${periodId}`;
