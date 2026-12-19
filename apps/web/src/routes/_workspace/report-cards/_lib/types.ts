import type {
  ReportCardExamRow,
  ReportCardRelease,
  ReportCardStudentRow,
} from "@/lib/domain/report-cards";
import type { Institution } from "../../../_components/layout/print-sheet";
import type { ChildExamResult } from "../../../portal/_lib/types";
import type { ExamYear } from "../../exams/_lib/types";
import type { AttendanceHistory } from "../../attendance/_lib/types";
import type { StudentSummary, YearOutcome } from "@/lib/directory/students";

export type { ExamYear };

interface Span {
  id: string;
  name: string;
  startDate: string;
  endDate: string;
}

/** One student's report card for a year, or for one of its terms. */
export interface ReportCard {
  institution: Institution;
  year: Span;
  term: Span | null;
  student: Pick<StudentSummary, "id" | "admissionNumber" | "dateOfBirth"> & {
    name: string;
    /** The group they were in that year, which is where their card is kept. */
    classId: string | null;
    className: string;
    sectionName: string;
    guardianName: string | null;
  };
  /** Finished and published exams, earliest first. */
  exams: ChildExamResult[];
  overall: { total: number; maxTotal: number; percent: number } | null;
  /** The days marked between `from` and `to`: a term or year, up to today. */
  attendance: AttendanceHistory["counts"] & { from: string; to: string };
  remarks: { teacher: string; principal: string };
  outcome: { kind: YearOutcome; movedTo: string } | null;
  /** Shared with the families. */
  released: boolean;
}

/** One group's report cards: who is in it and what has been written. */
export interface ReportCardsOverview {
  year: Span & { status: string; locked: boolean };
  term: Span | null;
  classId: string;
  className: string;
  exams: ReportCardExamRow[];
  released: ReportCardRelease | null;
  students: ReportCardStudentRow[];
}

/** Which year, and which term of it, a report card covers. Empty means the year running, and the whole of it. */
export interface Scope {
  yearId: string;
  termId: string;
}
