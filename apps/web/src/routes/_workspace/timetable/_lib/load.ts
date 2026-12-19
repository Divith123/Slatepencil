import { readFromApi } from "@/lib/api/read";
import type {
  CoverDay,
  Entry,
  Person,
  Place,
  RoomClash,
  Setup,
  Teacher,
  TeacherEntry,
} from "./types";

export const loadSetup = () =>
  readFromApi<Setup | null>("/v1/timetable/setup", (p) => p as unknown as Setup, null);

/** The lessons of a date with their cover; today when no date is given. */
export const loadCoverDay = (date?: string) =>
  readFromApi<CoverDay | null>(
    `/v1/timetable/cover${date ? `?date=${encodeURIComponent(date)}` : ""}`,
    (p) => p as unknown as CoverDay,
    null,
  );

export const loadRoomClashes = () =>
  readFromApi<RoomClash[]>("/v1/timetable/clashes", (p) => (p.rooms as RoomClash[]) ?? [], []);

/** One section's week, or `null` when there is no such section (or the viewer may not see it). */
export const loadClassGrid = (classId: string, sectionId: string | null) =>
  readFromApi<{ place: Place; entries: Entry[] } | null>(
    `/v1/timetable/class?classId=${encodeURIComponent(classId)}${sectionId ? `&sectionId=${encodeURIComponent(sectionId)}` : ""}`,
    (p) => p as unknown as { place: Place; entries: Entry[] },
    null,
  );

/**
 * The first class's week, for a screen that opens before it knows the class list. The server picks
 * the class the way the list is ordered; the screen checks it got the one it meant (see the page).
 */
export const loadFirstClassGrid = () =>
  readFromApi<{ place: Place; entries: Entry[] } | null>(
    "/v1/timetable/class?first=1",
    (p) => p as unknown as { place: Place; entries: Entry[] },
    null,
  );

export const loadTeachers = () =>
  readFromApi<Teacher[]>("/v1/timetable/teachers", (p) => (p.teachers as Teacher[]) ?? [], []);

/** One teacher's week across every class, or `null` when there is no such person. */
export const loadTeacherGrid = (memberId: string) =>
  readFromApi<{ teacher: Person; entries: TeacherEntry[] } | null>(
    `/v1/timetable/teachers/${encodeURIComponent(memberId)}`,
    (p) => p as unknown as { teacher: Person; entries: TeacherEntry[] },
    null,
  );
