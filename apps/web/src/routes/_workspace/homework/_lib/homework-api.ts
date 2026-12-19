import { apiArea } from "@/lib/api/client";
import { pageQuery, type Page } from "@/lib/lists/paged-list";
import type { Homework, HomeworkDetail, HomeworkQuery, HomeworkState } from "./types";

const FALLBACK = "Something went wrong. Try again.";
export const PAGE_SIZE = 100;

const send = apiArea("/v1/homework", FALLBACK);

const json = (body: unknown) => JSON.stringify(body);
const id = encodeURIComponent;
const readHomework = async (response: Response): Promise<HomeworkDetail> =>
  ((await response.json()) as { homework: HomeworkDetail }).homework;

export async function fetchHomework(
  query: HomeworkQuery,
  offset: number,
  signal?: AbortSignal,
): Promise<Page<Homework>> {
  const response = await send(
    `?${pageQuery(
      {
        q: query.q,
        classId: query.classId,
        subjectId: query.subjectId,
        due: query.due,
      },
      PAGE_SIZE,
      offset,
    )}`,
    { signal },
  );
  const page = (await response.json()) as { assignments: Homework[]; total: number };
  return { items: page.assignments, total: page.total };
}

export const fetchHomeworkOne = async (homeworkId: string): Promise<HomeworkDetail> =>
  readHomework(await send(`/${id(homeworkId)}`));

export interface NewHomeworkInput {
  classId: string;
  sectionId?: string | null;
  subjectId: string;
  title: string;
  instructions?: string;
  dueOn: string;
}

export const createHomework = async (input: NewHomeworkInput): Promise<HomeworkDetail> =>
  readHomework(await send("", { method: "POST", body: json(input) }));

export interface HomeworkChanges {
  title?: string;
  instructions?: string;
  dueOn?: string;
}

export const updateHomework = async (
  homeworkId: string,
  changes: HomeworkChanges,
): Promise<HomeworkDetail> =>
  readHomework(await send(`/${id(homeworkId)}`, { method: "PATCH", body: json(changes) }));

export const deleteHomework = async (homeworkId: string): Promise<void> => {
  await send(`/${id(homeworkId)}`, { method: "DELETE" });
};

/** One learner's mark, as it is sent to the register. */
export interface MarkInput {
  studentId: string;
  state: HomeworkState;
  handedOn?: string | null;
  note?: string;
  feedback?: string;
}

export const saveMarks = async (
  homeworkId: string,
  marks: readonly MarkInput[],
): Promise<HomeworkDetail> =>
  readHomework(await send(`/${id(homeworkId)}/marks`, { method: "POST", body: json({ marks }) }));
