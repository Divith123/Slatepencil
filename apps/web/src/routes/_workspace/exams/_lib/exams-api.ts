import { apiArea } from "@/lib/api/client";
import { pageQuery, type Page } from "@/lib/lists/paged-list";
import type {
  Exam,
  ExamDetail,
  ExamQuery,
  MarksSheet,
  Results,
  ResultRow,
  SubjectChoice,
} from "./types";

const FALLBACK = "Something went wrong. Try again.";
export const PAGE_SIZE = 100;

const send = apiArea("/v1/exams", FALLBACK);

const json = (body: unknown) => JSON.stringify(body);
const id = encodeURIComponent;
const readExam = async (response: Response): Promise<ExamDetail> =>
  ((await response.json()) as { exam: ExamDetail }).exam;

export async function fetchExams(
  query: ExamQuery,
  offset: number,
  signal?: AbortSignal,
): Promise<Page<Exam>> {
  const response = await send(
    `?${pageQuery(
      {
        q: query.q,
        classId: query.classId,
        yearId: query.yearId,
        status: query.status,
        sort: query.sort,
      },
      PAGE_SIZE,
      offset,
    )}`,
    { signal },
  );
  const page = (await response.json()) as { exams: Exam[]; total: number };
  return { items: page.exams, total: page.total };
}

export const fetchExam = async (examId: string) => readExam(await send(`/${id(examId)}`));

export interface NewExamInput {
  name: string;
  classIds: string[];
  startDate?: string | null;
  endDate?: string | null;
  gradeScale?: string;
  maxMarks?: number | string;
}

export async function createExams(input: NewExamInput): Promise<ExamDetail[]> {
  const response = await send("", { method: "POST", body: json(input) });
  return ((await response.json()) as { exams: ExamDetail[] }).exams;
}

export interface ExamChanges {
  name?: string;
  startDate?: string | null;
  endDate?: string | null;
  gradeScale?: string;
}

export const updateExam = async (examId: string, changes: ExamChanges) =>
  readExam(await send(`/${id(examId)}`, { method: "PATCH", body: json(changes) }));

export async function deleteExams(ids: readonly string[]): Promise<void> {
  await send("/delete", { method: "POST", body: json({ ids }) });
}

export interface PaperInput {
  subjectId?: string;
  maxMarks?: number;
  passMarks?: number;
  examDate?: string | null;
}

export const addPaper = async (examId: string, input: PaperInput) =>
  readExam(await send(`/${id(examId)}/papers`, { method: "POST", body: json(input) }));

export const updatePaper = async (examId: string, paperId: string, input: PaperInput) =>
  readExam(
    await send(`/${id(examId)}/papers/${id(paperId)}`, { method: "PATCH", body: json(input) }),
  );

export const removePapers = async (examId: string, paperIds: readonly string[]) =>
  readExam(
    await send(`/${id(examId)}/papers/delete`, { method: "POST", body: json({ ids: paperIds }) }),
  );

export async function fetchMarks(examId: string): Promise<MarksSheet> {
  return (await (await send(`/${id(examId)}/marks`)).json()) as MarksSheet;
}

/** One mark: a number, "A" for an absence, or empty to take the entry away. */
export async function saveMark(
  examId: string,
  studentId: string,
  paperId: string,
  value: string,
): Promise<void> {
  await send(`/${id(examId)}/marks`, {
    method: "POST",
    body: json({ entries: [{ studentId, paperId, value }] }),
  });
}

export async function fetchResults(examId: string): Promise<Results> {
  const page = (await (await send(`/${id(examId)}/results`)).json()) as Omit<Results, "results"> & {
    results: (ResultRow & { studentId: string })[];
  };
  // The table names a row by its `id`, which for a result is the student.
  for (const row of page.results) row.id = row.studentId;
  return page;
}

export const publishExam = async (examId: string) =>
  readExam(await send(`/${id(examId)}/publish`, { method: "POST" }));

export const unpublishExam = async (examId: string) =>
  readExam(await send(`/${id(examId)}/unpublish`, { method: "POST" }));

export async function fetchSubjects(): Promise<SubjectChoice[]> {
  const response = await send("/subjects");
  return ((await response.json()) as { subjects: SubjectChoice[] }).subjects;
}
