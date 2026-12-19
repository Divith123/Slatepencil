import { apiArea } from "@/lib/api/client";
import { readFromApi } from "@/lib/api/read";
import { pageQuery, type Page } from "@/lib/lists/paged-list";

export type Gender = "male" | "female" | "other";
export type GuardianRelation = "father" | "mother" | "guardian" | "other";

export const GENDER_LABELS: Record<Gender, string> = {
  male: "Male",
  female: "Female",
  other: "Other",
};

export const RELATION_LABELS: Record<GuardianRelation, string> = {
  father: "Father",
  mother: "Mother",
  guardian: "Guardian",
  other: "Other",
};

/** Whether the student is at the institution now, or has graduated or left. */
type StudentStatus = "active" | "former";

export type YearOutcome = "promoted" | "repeated" | "graduated" | "left";

/** A student as the list shows them. */
export interface StudentSummary {
  id: string;
  admissionNumber: string | null;
  firstName: string;
  lastName: string;
  gender: Gender | null;
  /** `YYYY-MM-DD`. */
  dateOfBirth: string | null;
  classId: string | null;
  className: string | null;
  sectionId: string | null;
  sectionName: string | null;
  status: StudentStatus;
  guardianName: string | null;
  guardianPhone: string | null;
}

/** A column's sort key, with a leading "-" for descending: "name", "-dob", "recent". */
export type StudentSort = string;

export interface StudentQuery {
  q: string;
  /** A class id, `none` for students without one, or empty for all. */
  classId: string;
  /** Empty for the students here now, `former` for those who graduated or left. */
  status: string;
  sort: StudentSort;
}

const PAGE_SIZE = 100;

const send = apiArea("/v1/students", "Something went wrong. Try again.");

export async function fetchStudents(
  query: StudentQuery,
  offset: number,
  signal?: AbortSignal,
): Promise<Page<StudentSummary>> {
  const response = await send(
    `?${pageQuery({ q: query.q, classId: query.classId, status: query.status, sort: query.sort }, PAGE_SIZE, offset)}`,
    { signal },
  );
  const page = (await response.json()) as { students: StudentSummary[]; total: number };
  return { items: page.students, total: page.total };
}

/** How many students there are, for the setup checklist. */
export const loadStudentCount = () =>
  readFromApi<number>("/v1/students?limit=1", (payload) => Number(payload.total) || 0, 0);

/** The first page of students, name order, as the list opens. */
export const loadStudents = () =>
  readFromApi<{ students: StudentSummary[]; total: number }>(
    `/v1/students?sort=name&limit=${PAGE_SIZE}`,
    (payload) => ({
      students: (payload.students as StudentSummary[]) ?? [],
      total: Number(payload.total) || 0,
    }),
    { students: [], total: 0 },
  );
