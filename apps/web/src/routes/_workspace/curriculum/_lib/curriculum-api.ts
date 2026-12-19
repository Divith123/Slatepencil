import type {
  SyllabusDetailDto,
  SyllabusTopicDto,
  SyllabusUnitInput,
} from "@/lib/domain/curriculum";

import { apiArea } from "@/lib/api/client";

const send = apiArea("/v1/curriculum", "The curriculum could not be reached.");

async function one(response: Response): Promise<SyllabusDetailDto> {
  return ((await response.json()) as { syllabus: SyllabusDetailDto }).syllabus;
}

export const createSyllabus = async (classId: string, subjectId: string, yearId: string) =>
  one(await send("", { method: "POST", body: JSON.stringify({ classId, subjectId, yearId }) }));

export const saveDraft = async (id: string, units: SyllabusUnitInput[], note: string) =>
  one(await send(`/${id}/draft`, { method: "PUT", body: JSON.stringify({ units, note }) }));

export const discardDraft = async (id: string) =>
  one(await send(`/${id}/draft`, { method: "DELETE" }));

export const publishDraft = async (id: string) =>
  one(await send(`/${id}/publish`, { method: "POST" }));

export const markCovered = async (
  id: string,
  mark: { lineage: string; sectionId: string | null; covered: boolean; coveredOn?: string },
) => one(await send(`/${id}/coverage`, { method: "PUT", body: JSON.stringify(mark) }));

export async function fetchVersion(id: string, version: number): Promise<SyllabusTopicDto[]> {
  return (
    (await (await send(`/${id}/versions/${version}`)).json()) as { topics: SyllabusTopicDto[] }
  ).topics;
}

export async function removeSyllabus(id: string): Promise<void> {
  await send(`/${id}`, { method: "DELETE" });
}
