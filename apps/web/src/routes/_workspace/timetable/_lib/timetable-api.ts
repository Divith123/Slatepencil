import { apiArea } from "@/lib/api/client";
import type {
  Busy,
  CoverDay,
  CoverLesson,
  DayId,
  Entry,
  Period,
  Person,
  Place,
  RoomInUse,
  Subject,
  TeacherEntry,
} from "./types";

const send = apiArea("/v1/timetable", "Something went wrong. Try again.");

const json = (body: unknown) => JSON.stringify(body);
const id = encodeURIComponent;

export interface PlaceKey {
  classId: string;
  sectionId: string | null;
}

const placeQuery = (key: PlaceKey): string => {
  const params = new URLSearchParams({ classId: key.classId });
  if (key.sectionId) params.set("sectionId", key.sectionId);
  return params.toString();
};

export async function fetchClassGrid(key: PlaceKey): Promise<{ place: Place; entries: Entry[] }> {
  return (await (await send(`/class?${placeQuery(key)}`)).json()) as {
    place: Place;
    entries: Entry[];
  };
}

export interface SlotFacts {
  entry: Entry | null;
  busy: Busy[];
  rooms: RoomInUse[];
}

export async function fetchSlot(key: PlaceKey, day: DayId, periodId: string): Promise<SlotFacts> {
  const query = `${placeQuery(key)}&day=${day}&periodId=${id(periodId)}`;
  return (await (await send(`/slot?${query}`)).json()) as SlotFacts;
}

export interface SlotInput {
  subjectId: string;
  teacherId: string | null;
  room: string;
}

export async function saveSlot(
  key: PlaceKey,
  day: DayId,
  periodId: string,
  input: SlotInput,
): Promise<Entry> {
  const response = await send("/slot", {
    method: "PUT",
    body: json({ ...key, sectionId: key.sectionId ?? undefined, day, periodId, ...input }),
  });
  return ((await response.json()) as { entry: Entry }).entry;
}

export async function clearSlot(key: PlaceKey, day: DayId, periodId: string): Promise<void> {
  await send("/slot/clear", {
    method: "POST",
    body: json({ ...key, sectionId: key.sectionId ?? undefined, day, periodId }),
  });
}

export async function fetchCoverDay(date: string): Promise<CoverDay> {
  return (await (await send(`/cover?date=${id(date)}`)).json()) as CoverDay;
}

/** One lesson on one date, named by its group, its period and the date. */
export interface CoverPlace extends PlaceKey {
  periodId: string;
  date: string;
}

export async function arrangeCover(
  lesson: CoverPlace,
  input: { substituteId: string; reason: string },
): Promise<CoverLesson> {
  const response = await send("/cover", {
    method: "PUT",
    body: json({ ...lesson, sectionId: lesson.sectionId ?? undefined, ...input }),
  });
  return ((await response.json()) as { lesson: CoverLesson }).lesson;
}

export async function clearCover(lesson: CoverPlace): Promise<void> {
  await send("/cover/clear", {
    method: "POST",
    body: json({ ...lesson, sectionId: lesson.sectionId ?? undefined }),
  });
}

export async function fetchTeacherGrid(
  memberId: string,
): Promise<{ teacher: Person; entries: TeacherEntry[] }> {
  return (await (await send(`/teachers/${id(memberId)}`)).json()) as {
    teacher: Person;
    entries: TeacherEntry[];
  };
}

export interface PeriodInput {
  name?: string;
  startTime?: string;
  endTime?: string;
  isBreak?: boolean;
}

export async function createPeriod(input: Required<PeriodInput>): Promise<Period> {
  const response = await send("/periods", { method: "POST", body: json(input) });
  return ((await response.json()) as { period: Period }).period;
}

export async function updatePeriod(periodId: string, changes: PeriodInput): Promise<Period> {
  const response = await send(`/periods/${id(periodId)}`, { method: "PATCH", body: json(changes) });
  return ((await response.json()) as { period: Period }).period;
}

export async function removePeriod(periodId: string): Promise<number> {
  const response = await send(`/periods/${id(periodId)}`, { method: "DELETE" });
  return ((await response.json()) as { removedLessons: number }).removedLessons;
}

export interface DayPlan {
  start: string;
  lessonMinutes: number;
  lessons: number;
  breakAfter?: number;
  breakMinutes?: number;
}

export async function generatePeriods(plan: DayPlan, dryRun: boolean): Promise<Period[]> {
  const response = await send("/periods/generate", {
    method: "POST",
    body: json({ ...plan, dryRun }),
  });
  return ((await response.json()) as { periods: Period[] }).periods;
}

export async function createSubjects(input: { names: string; code?: string }): Promise<Subject[]> {
  const response = await send("/subjects", { method: "POST", body: json(input) });
  return ((await response.json()) as { subjects: Subject[] }).subjects;
}

export async function updateSubject(
  subjectId: string,
  changes: { name?: string; code?: string },
): Promise<Subject> {
  const response = await send(`/subjects/${id(subjectId)}`, {
    method: "PATCH",
    body: json(changes),
  });
  return ((await response.json()) as { subject: Subject }).subject;
}

export async function removeSubject(subjectId: string): Promise<number> {
  const response = await send(`/subjects/${id(subjectId)}`, { method: "DELETE" });
  return ((await response.json()) as { removedLessons: number }).removedLessons;
}
