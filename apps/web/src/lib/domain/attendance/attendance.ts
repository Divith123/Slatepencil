/**
 * Attendance shapes shared by the API (which returns them) and the web app (which renders
 * them). Keeping one definition means the two can never drift.
 */

/** The mark a student gets for a day. A day with no mark means the register was not taken. */
export type AttendanceStatus = "present" | "absent" | "late" | "leave";

/** How many days carry each mark. */
export interface AttendanceCounts {
  present: number;
  late: number;
  absent: number;
  leave: number;
}

/** One student's attendance over a stretch of days: the totals and every marked day. */
export interface AttendanceHistory {
  from: string;
  to: string;
  student: {
    id: string;
    firstName: string;
    lastName: string;
    admissionNumber: string | null;
    className: string | null;
    sectionName: string | null;
  };
  counts: AttendanceCounts & { marked: number; percent: number | null };
  records: { date: string; status: AttendanceStatus; note: string; markedByName: string }[];
  /** The recorded changes to the marks of this stretch, newest first. */
  changes: AttendanceHistoryChange[];
}

/** A change to a mark after it was first saved: what it was, what it became, who changed it and why. */
export interface AttendanceHistoryChange {
  date: string;
  priorStatus: AttendanceStatus | null;
  newStatus: AttendanceStatus | null;
  reason: string;
  actorName: string;
  at: string;
}
