import type {
  BlueprintDto,
  BlueprintRule,
  ExamPaperChoiceDto,
  PaperDrawDto,
  PaperDrawListDto,
  PaperDrawSummaryDto,
} from "@/lib/domain/questions";

import { apiArea } from "@/lib/api/client";
import { pageQuery, type Page } from "@/lib/lists/paged-list";

export const PAPER_PAGE_SIZE = 50;

const send = apiArea("/v1/question-blueprints", "The question bank could not be reached.");

const json = (body: unknown) => JSON.stringify(body);
const id = encodeURIComponent;
const blueprint = async (response: Response): Promise<BlueprintDto> =>
  ((await response.json()) as { blueprint: BlueprintDto }).blueprint;

export interface BlueprintInput {
  name: string;
  rules: BlueprintRule[];
}

export const createBlueprint = async (
  subjectId: string,
  input: BlueprintInput,
): Promise<BlueprintDto> =>
  blueprint(await send("", { method: "POST", body: json({ subjectId, ...input }) }));

export const saveBlueprint = async (
  blueprintId: string,
  input: BlueprintInput,
): Promise<BlueprintDto> =>
  blueprint(await send(`/${id(blueprintId)}`, { method: "PUT", body: json(input) }));

const act = (action: string) => async (blueprintId: string) =>
  blueprint(await send(`/${id(blueprintId)}/${action}`, { method: "POST" }));

export const approveBlueprint = act("approve");
export const retireBlueprint = act("retire");
export const copyBlueprint = act("copy");

export async function removeBlueprint(blueprintId: string): Promise<void> {
  await send(`/${id(blueprintId)}`, { method: "DELETE" });
}

export async function drawPaper(
  blueprintId: string,
  input: { name: string; seed?: string; paperId?: string },
): Promise<PaperDrawDto> {
  const response = await send(`/${id(blueprintId)}/papers`, {
    method: "POST",
    body: json(input),
  });
  return ((await response.json()) as { paper: PaperDrawDto }).paper;
}

export async function fetchExamPapers(blueprintId: string): Promise<ExamPaperChoiceDto[]> {
  const response = await send(`/${id(blueprintId)}/exam-papers`);
  return ((await response.json()) as { papers: ExamPaperChoiceDto[] }).papers;
}

export async function fetchPapers(
  query: { q: string; subjectId: string },
  offset: number,
  signal?: AbortSignal,
): Promise<Page<PaperDrawSummaryDto>> {
  const response = await send(
    `/papers?${pageQuery({ subjectId: query.subjectId }, PAPER_PAGE_SIZE, offset)}`,
    { signal },
  );
  const page = (await response.json()) as PaperDrawListDto;
  return { items: page.papers, total: page.total };
}
