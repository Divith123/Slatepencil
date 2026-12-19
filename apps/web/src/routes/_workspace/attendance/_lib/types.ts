import type {
  AttendanceCounts,
  AttendanceHistory,
  AttendanceHistoryChange,
  AttendanceStatus,
} from "@/lib/domain/attendance";

export type { AttendanceHistory, AttendanceStatus };

export const STATUSES: readonly AttendanceStatus[] = ["present", "absent", "late", "leave"];

export const STATUS_LABELS: Record<AttendanceStatus, string> = {
  present: "Present",
  absent: "Absent",
  late: "Late",
  leave: "On leave",
};

/** The one or two letters a register shows for each mark, as paper registers do. */
export const STATUS_LETTERS: Record<AttendanceStatus, string> = {
  present: "P",
  absent: "A",
  late: "L",
  leave: "Lv",
};

export const STATUS_COLORS: Record<AttendanceStatus, "green" | "red" | "amber" | "pink"> = {
  present: "green",
  absent: "red",
  late: "amber",
  leave: "pink",
};

/** One register that can be taken: a section of a class, or a class that has none. */
export interface OverviewRow extends AttendanceCounts {
  key: string;
  classId: string;
  className: string;
  sectionId: string | null;
  sectionName: string | null;
  classTeacher: { id: string; name: string; image: string | null } | null;
  students: number;
  marked: number;
}

export interface Overview {
  date: string;
  today: string;
  workingDay: boolean;
  rows: OverviewRow[];
}

/** One student, as a register reads them: who they are and how they were marked. */
export interface RegisterStudent {
  id: string;
  firstName: string;
  lastName: string;
  admissionNumber: string | null;
  status: AttendanceStatus | null;
  note: string;
}

export interface Register {
  date: string;
  today: string;
  workingDay: boolean;
  classId: string;
  className: string;
  sectionId: string | null;
  sectionName: string | null;
  students: RegisterStudent[];
  /** Who first took the register, and when, once someone has. */
  postedBy: { name: string; at: string } | null;
  /** Who last changed a mark after the register was first taken, and when. */
  correctedBy: { name: string; at: string } | null;
  /** How many marks have been changed since the register was first taken. */
  corrections: number;
  /** Bumped by every save that changed something; a save naming an older one is turned away. */
  revision: number;
  /** The recorded changes, newest first, capped at fifty. */
  changes: RegisterChange[];
}

/** A change to a mark after it was first saved: what it was, what it became, who changed it and why. */
export interface RegisterChange extends AttendanceHistoryChange {
  studentId: string;
  studentName: string;
  priorNote: string;
  newNote: string;
}

/** One lesson of a day that holds its own register, read off the timetable. */
export interface PeriodSlot {
  entryId: string;
  periodName: string;
  startTime: string;
  endTime: string;
  subjectName: string;
  teacherName: string | null;
  className: string;
  sectionId: string | null;
  sectionName: string | null;
  taken: boolean;
  students: number;
  marked: number;
}

export interface Periods {
  date: string;
  today: string;
  workingDay: boolean;
  slots: PeriodSlot[];
}

export interface PeriodRegister {
  date: string;
  today: string;
  workingDay: boolean;
  classId: string;
  className: string;
  sectionId: string | null;
  sectionName: string | null;
  entryId: string;
  periodName: string;
  startTime: string;
  endTime: string;
  subjectName: string;
  teacherName: string | null;
  students: RegisterStudent[];
  postedBy: { name: string; at: string } | null;
  correctedBy: { name: string; at: string } | null;
  corrections: number;
  revision: number;
  changes: RegisterChange[];
}

/** One register that a past school day expected and never got. */
interface PostingMissing {
  date: string;
  classId: string;
  className: string;
  sectionId: string | null;
  sectionName: string | null;
}

/** How the last few school days were covered: what was expected, what was taken, what is missing. */
export interface Posting {
  today: string;
  /** The oldest school day counted, or null when the window holds none. */
  from: string | null;
  /** How many school days the window actually covers, which can be short at a week's start. */
  days: number;
  expected: number;
  posted: number;
  percent: number | null;
  /** The missing registers, newest day first, capped at fifty. */
  missing: PostingMissing[];
  missingTotal: number;
  /** Registers that were taken but left people unmarked, newest day first, capped at fifty. */
  partial: PostingMissing[];
  partialTotal: number;
}

export interface ReportRow extends AttendanceCounts {
  /** The student's id; it is what the row is opened by. */
  id: string;
  firstName: string;
  lastName: string;
  admissionNumber: string | null;
  className: string | null;
  sectionName: string | null;
  marked: number;
  percent: number | null;
}

export type ReportSort = "attendance" | "absences" | "name";

/** "Class 5 · A", or just "Class 5" for a register with no section. */
export const registerName = (row: { className: string; sectionName: string | null }): string =>
  row.sectionName ? `${row.className} · ${row.sectionName}` : row.className;

/** Where a register stands: nothing taken, partly taken, or every student marked. */
export type Progress = "empty" | "none" | "partial" | "done";

export function progressOf(row: { students: number; marked: number }): Progress {
  if (row.students === 0) return "empty";
  if (row.marked === 0) return "none";
  return row.marked >= row.students ? "done" : "partial";
}
