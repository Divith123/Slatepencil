import { canDo, loadAccess } from "@/lib/auth/permissions";
import { redirect } from "@/lib/nav";

import type {
  BlueprintDto,
  PaperDrawDto,
  PaperDrawListDto,
  QuestionCountsDto,
  QuestionDetailDto,
  QuestionListDto,
  QuestionTagDto,
} from "@/lib/domain/questions";

import { readFromApi } from "@/lib/api/read";
import { requireReadyWorkspace } from "@/lib/workspace/gate";
import { PAPER_PAGE_SIZE } from "./blueprints/blueprints-api";
import { PAGE_SIZE } from "./bank/questions-api";
import type { SubjectChoice } from "./types";

const NO_COUNTS: QuestionCountsDto = { approved: 0, inReview: 0, drafts: 0, retired: 0 };

/** The first page of questions, the newest change first, with how the whole bank stands. */
export const loadQuestions = () =>
  readFromApi<QuestionListDto>(
    `/v1/questions?limit=${PAGE_SIZE}`,
    (payload) => ({
      questions: (payload.questions as QuestionListDto["questions"]) ?? [],
      total: Number(payload.total) || 0,
      counts: (payload.counts as QuestionCountsDto) ?? NO_COUNTS,
    }),
    { questions: [], total: 0, counts: NO_COUNTS },
  );

/** One question with every version, its history and the papers that used it; null when it is not here. */
export const loadQuestion = (id: string) =>
  readFromApi<QuestionDetailDto | null>(
    `/v1/questions/${encodeURIComponent(id)}`,
    (payload) => (payload.question as QuestionDetailDto) ?? null,
    null,
  );

/** The tags in use in the bank, or in one subject of it, with how many questions papers may draw from each. */
export const loadTags = (subjectId?: string) =>
  readFromApi<QuestionTagDto[]>(
    `/v1/questions/tags${subjectId ? `?subjectId=${encodeURIComponent(subjectId)}` : ""}`,
    (payload) => (payload.tags as QuestionTagDto[]) ?? [],
    [],
  );

export const loadBlueprints = () =>
  readFromApi<BlueprintDto[]>(
    "/v1/question-blueprints",
    (payload) => (payload.blueprints as BlueprintDto[]) ?? [],
    [],
  );

export const loadBlueprint = (id: string) =>
  readFromApi<BlueprintDto | null>(
    `/v1/question-blueprints/${encodeURIComponent(id)}`,
    (payload) => (payload.blueprint as BlueprintDto) ?? null,
    null,
  );

export const loadBlueprintPapers = (id: string) =>
  readFromApi<PaperDrawListDto>(
    `/v1/question-blueprints/${encodeURIComponent(id)}/papers`,
    (payload) => ({
      papers: (payload.papers as PaperDrawListDto["papers"]) ?? [],
      total: Number(payload.total) || 0,
    }),
    { papers: [], total: 0 },
  );

export const loadPapers = () =>
  readFromApi<PaperDrawListDto>(
    `/v1/question-blueprints/papers?limit=${PAPER_PAGE_SIZE}`,
    (payload) => ({
      papers: (payload.papers as PaperDrawListDto["papers"]) ?? [],
      total: Number(payload.total) || 0,
    }),
    { papers: [], total: 0 },
  );

/** One drawn paper; the answer key comes with it when asked for and the viewer may have it. */
export const loadPaper = (id: string, withKey: boolean) =>
  readFromApi<PaperDrawDto | null>(
    `/v1/question-blueprints/papers/${encodeURIComponent(id)}${withKey ? "?key=true" : ""}`,
    (payload) => (payload.paper as PaperDrawDto) ?? null,
    null,
  );

export const loadSubjects = () =>
  readFromApi<SubjectChoice[]>(
    "/v1/timetable/subjects",
    (payload) => (payload.subjects as SubjectChoice[]) ?? [],
    [],
  );

/** What the viewer may do in the question bank, or a redirect to the dashboard when they may not look. */
export async function requireQuestionAccess() {
  const access = await loadAccess();
  if (!access || !canDo(access.permissions, "questions.view")) redirect("/dashboard");
  return {
    canEdit: canDo(access.permissions, "questions.edit"),
    canOversee: canDo(access.permissions, "questions.delete"),
  };
}

/** What every page of one record needs before it loads: the workspace is ready, the viewer's rights, the record's id and the tab asked for. */
export async function openRecord(
  params: Promise<{ id: string }>,
  searchParams: Promise<{ tab?: string }>,
) {
  const [, access, { id }, { tab }] = await Promise.all([
    requireReadyWorkspace(),
    requireQuestionAccess(),
    params,
    searchParams,
  ]);
  return { access, id, tab };
}
