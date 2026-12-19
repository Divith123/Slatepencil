export type ExamStatus = "draft" | "published";

export type ScaleId = "letter" | "points10" | "gpa4" | "percent";

/** How far the marking has got: marks in, of those the group's students and subjects call for. */
export interface ExamProgress {
  papers: number;
  students: number;
  entered: number;
  expected: number;
}

export interface Exam {
  id: string;
  classId: string;
  className: string;
  yearId: string;
  yearName: string;
  /** The year is closed: nothing about the exam can change until it is reopened. */
  locked: boolean;
  name: string;
  /** `YYYY-MM-DD`. */
  startDate: string | null;
  endDate: string | null;
  gradeScale: ScaleId;
  status: ExamStatus;
  progress: ExamProgress;
}

/** One subject's test within an exam. The product says "subject"; the server calls it a paper. */
export interface Paper {
  id: string;
  subjectId: string;
  subjectName: string;
  subjectCode: string;
  maxMarks: number;
  passMarks: number;
  examDate: string | null;
}

export type ExamDetail = Exam & { papers: Paper[] };

/** What a student has in one paper: marks, or an absence. Nothing recorded is not in the record at all. */
export interface Mark {
  marks: number | null;
  absent: boolean;
}

export interface SheetStudent {
  id: string;
  name: string;
  admissionNumber: string | null;
  sectionId: string | null;
  sectionName: string | null;
  marks: Record<string, Mark>;
}

export interface MarksSheet {
  papers: Paper[];
  students: SheetStudent[];
}

export interface ResultRow {
  /** The student's id, which is also what the table calls the row. */
  id: string;
  name: string;
  admissionNumber: string | null;
  sectionName: string | null;
  complete: boolean;
  missing: number;
  total: number;
  maxTotal: number;
  percent: number;
  grade: string;
  points: number;
  failed: string[];
  passed: boolean | null;
  rank: number | null;
  marks: Record<string, Mark>;
}

interface ResultsSummary {
  students: number;
  complete: number;
  passed: number;
  passRate: number | null;
  average: number | null;
  highest: number | null;
}

export interface Results {
  papers: Paper[];
  results: ResultRow[];
  summary: ResultsSummary;
}

/** An academic year exams are filed under, with its terms. */
export interface ExamYear {
  id: string;
  name: string;
  status: string;
  startDate: string;
  endDate: string;
  /** How many exams are filed under it. */
  exams: number;
  terms: { id: string; name: string; startDate: string; endDate: string }[];
}

export interface ExamQuery {
  q: string;
  classId: string;
  yearId: string;
  status: string;
  sort: string;
}

/** A subject the institution teaches, which an exam can have a paper in. */
export interface SubjectChoice {
  id: string;
  name: string;
  code: string;
}
