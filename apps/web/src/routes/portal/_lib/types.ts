import type { Terms } from "@/lib/institution/terms";
import type { AttendanceStatus } from "../../_workspace/attendance/_lib/types";
import type { Charge, PaymentSummary } from "../../_workspace/fees/_lib/types";
import type { Exam, Mark, Paper } from "../../_workspace/exams/_lib/types";
import type { DayId } from "../../_workspace/timetable/_lib/types";

type Relation = "father" | "mother" | "guardian" | "other";

interface School {
  name: string;
  logo: string | null;
  phone: string;
  email: string;
  address: string;
  currency: string;
  timezone: string;
}

/** One of the signed-in parent's children. */
export interface Child {
  id: string;
  name: string;
  admissionNumber: string | null;
  className: string | null;
  sectionName: string | null;
  relation: Relation;
}

/** Who is signed in, their school and their children: what every portal page is framed by. */
export interface Me {
  parentName: string;
  school: School;
  children: Child[];
}

export interface PortalNotice {
  id: string;
  title: string;
  body: string;
  pinned: boolean;
  /** `YYYY-MM-DD`, on the school's calendar. */
  publishedOn: string;
  expiresOn: string | null;
  postedBy: string;
  /** The school asks every reader to confirm it. */
  requireAcknowledgement: boolean;
  /** The viewer confirmed the words as they are now. */
  acknowledged: boolean;
  /** The viewer confirmed an earlier version; the words have changed since. */
  acknowledgedEarlier: boolean;
}

export interface ChildCard extends Child {
  attendance: { percent: number | null; marked: number; absent: number };
  fees: { owed: number; overdue: number };
}

export interface Overview {
  parentName: string;
  school: School;
  today: string;
  children: ChildCard[];
  notices: PortalNotice[];
}

/** One day the school marked. */
export interface AttendanceDay {
  date: string;
  status: AttendanceStatus;
  note: string;
}

export interface AttendanceMonth {
  child: Child;
  /** `YYYY-MM`. */
  month: string;
  today: string;
  counts: {
    present: number;
    late: number;
    absent: number;
    leave: number;
    marked: number;
    percent: number | null;
  };
  days: AttendanceDay[];
}

export interface ParentFees {
  child: Child;
  currency: string;
  today: string;
  owed: number;
  overdue: number;
  charges: Omit<Charge, "studentId" | "feeItemId" | "discountNote">[];
  payments: (Pick<
    PaymentSummary,
    "id" | "receiptNumber" | "amount" | "method" | "paidOn" | "reference"
  > & { voided: boolean })[];
}

/** One published exam as a parent sees it: their child's marks, total, grade, verdict and place. */
export interface ChildExamResult {
  exam: Pick<Exam, "id" | "name" | "startDate" | "endDate" | "gradeScale">;
  subjects: (Pick<Paper, "maxMarks" | "passMarks"> & Mark & { subject: string })[];
  total: number;
  maxTotal: number;
  percent: number;
  grade: string;
  /** Null while a mark is still to come. */
  passed: boolean | null;
  rank: number | null;
  /** How many in the group were given a place. */
  ranked: number;
  notPassedIn: string[];
}

/** A report card the school has shared: for a year, or one of its terms. */
interface SharedReportCard {
  yearId: string;
  yearName: string;
  termId: string | null;
  termName: string | null;
  releasedAt: string;
}

export interface ParentResults {
  child: Child;
  placed: boolean;
  results: ChildExamResult[];
  reportCards: SharedReportCard[];
}

export interface ParentTimetable {
  child: Child;
  placed: boolean;
  days: DayId[];
  periods: { id: string; name: string; startTime: string; endTime: string; isBreak: boolean }[];
  lessons: {
    day: DayId;
    periodId: string;
    subject: string;
    teacher: string | null;
    room: string;
  }[];
}

/** "Class 1 · A", or just the class, or nothing for a child who has not been placed. */
export function placeOf(
  child: Pick<Child, "className" | "sectionName">,
  terms: Pick<Terms, "group">,
): string {
  if (!child.className) return `Not in a ${terms.group.one.toLowerCase()} yet`;
  return child.sectionName ? `${child.className} · ${child.sectionName}` : child.className;
}
