/**
 * Report-card overview shapes shared by the API (which returns them) and the web app
 * (which renders them). The year and term spans differ slightly between the two sides,
 * so only the row shapes that are identical are shared here.
 */

/** One exam as it appears in the report-cards overview list. */
export interface ReportCardExamRow {
  id: string;
  name: string;
  startDate: string | null;
  status: string;
}

/** One student's summary row in the report-cards overview table. */
export interface ReportCardStudentRow {
  id: string;
  name: string;
  admissionNumber: string | null;
  sectionName: string | null;
  examCount: number;
  percent: number | null;
  teacherRemark: string;
  principalRemark: string;
}

/** Who released the report cards, and when. */
export interface ReportCardRelease {
  at: string;
  by: string;
}
