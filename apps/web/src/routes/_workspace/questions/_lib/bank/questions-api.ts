import type {
  QuestionCountsDto,
  QuestionDetailDto,
  QuestionDto,
  QuestionFields,
  QuestionListDto,
} from "@/lib/domain/questions";

import { apiArea } from "@/lib/api/client";
import { pageQuery, type Page } from "@/lib/lists/paged-list";
import type { QuestionFilters } from "../types";

export const PAGE_SIZE = 50;

const send = apiArea("/v1/questions", "The question bank could not be reached.");

const json = (body: unknown) => JSON.stringify(body);
const id = encodeURIComponent;
const detail = async (response: Response): Promise<QuestionDetailDto> =>
  ((await response.json()) as { question: QuestionDetailDto }).question;

export async function fetchQuestions(
  query: QuestionFilters & { q: string },
  offset: number,
  signal?: AbortSignal,
): Promise<Page<QuestionDto, QuestionCountsDto>> {
  const response = await send(`?${pageQuery(query, PAGE_SIZE, offset)}`, { signal });
  const page = (await response.json()) as QuestionListDto;
  return { items: page.questions, total: page.total, meta: page.counts };
}

export const fetchQuestion = async (questionId: string): Promise<QuestionDetailDto> =>
  detail(await send(`/${id(questionId)}`));

export const createQuestion = async (
  subjectId: string,
  fields: QuestionFields,
): Promise<QuestionDetailDto> =>
  detail(await send("", { method: "POST", body: json({ subjectId, ...fields }) }));

export const saveDraft = async (
  questionId: string,
  fields: QuestionFields,
): Promise<QuestionDetailDto> =>
  detail(await send(`/${id(questionId)}/draft`, { method: "PUT", body: json(fields) }));

export const discardDraft = async (questionId: string): Promise<{ removed: boolean }> =>
  (await (await send(`/${id(questionId)}/draft`, { method: "DELETE" })).json()) as {
    removed: boolean;
  };

const act = (action: string) => async (questionId: string, body?: unknown) =>
  detail(
    await send(`/${id(questionId)}/${action}`, {
      method: "POST",
      ...(body === undefined ? {} : { body: json(body) }),
    }),
  );

export const submitQuestion = act("submit");
export const approveQuestion = act("approve");
export const retireQuestion = act("retire");
export const reinstateQuestion = act("reinstate");
export const returnQuestion = (questionId: string, note: string) =>
  act("return")(questionId, { note });

export async function removeQuestion(questionId: string): Promise<void> {
  await send(`/${id(questionId)}`, { method: "DELETE" });
}
