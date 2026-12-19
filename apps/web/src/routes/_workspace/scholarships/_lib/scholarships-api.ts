import type {
  AwardCountsDto,
  AwardDetailDto,
  AwardDto,
  AwardListDto,
  AwardOutcomeDto,
  SchemeDto,
  SchemeInput,
} from "@/lib/domain/scholarships";

import { apiArea } from "@/lib/api/client";
import { pageQuery, type Page } from "@/lib/lists/paged-list";
import type { AwardFilters } from "./types";

export const PAGE_SIZE = 50;

const send = apiArea("/v1/scholarships", "Scholarships could not be reached.");

const json = (body: unknown) => JSON.stringify(body);
const id = encodeURIComponent;
const scheme = async (response: Response): Promise<SchemeDto> =>
  ((await response.json()) as { scheme: SchemeDto }).scheme;
const award = async (response: Response): Promise<AwardDetailDto> =>
  ((await response.json()) as { award: AwardDetailDto }).award;

export async function fetchAwards(
  query: AwardFilters & { q: string },
  offset: number,
  signal?: AbortSignal,
): Promise<Page<AwardDto, AwardCountsDto>> {
  const response = await send(`/awards?${pageQuery(query, PAGE_SIZE, offset)}`, { signal });
  const page = (await response.json()) as AwardListDto;
  return { items: page.awards, total: page.total, meta: page.counts };
}

export const raiseAward = async (input: {
  schemeId: string;
  studentId: string;
  statement: string;
}): Promise<AwardDetailDto> => award(await send("/awards", { method: "POST", body: json(input) }));

export async function decideAward(
  awardId: string,
  decision: "approve" | "reject",
  note: string,
): Promise<AwardOutcomeDto> {
  const response = await send(`/awards/${id(awardId)}/decision`, {
    method: "POST",
    body: json({ decision, note }),
  });
  return (await response.json()) as AwardOutcomeDto;
}

export async function revokeAward(awardId: string, reason: string): Promise<AwardOutcomeDto> {
  const response = await send(`/awards/${id(awardId)}/revoke`, {
    method: "POST",
    body: json({ reason }),
  });
  return (await response.json()) as AwardOutcomeDto;
}

export async function syncAward(awardId: string): Promise<AwardOutcomeDto> {
  return (await (
    await send(`/awards/${id(awardId)}/sync`, { method: "POST" })
  ).json()) as AwardOutcomeDto;
}

export const createScheme = async (input: SchemeInput): Promise<SchemeDto> =>
  scheme(await send("/schemes", { method: "POST", body: json(input) }));

export const updateScheme = async (schemeId: string, input: SchemeInput): Promise<SchemeDto> =>
  scheme(await send(`/schemes/${id(schemeId)}`, { method: "PUT", body: json(input) }));

const act = (action: "close" | "reopen") => async (schemeId: string) =>
  scheme(await send(`/schemes/${id(schemeId)}/${action}`, { method: "POST" }));

export const closeScheme = act("close");
export const reopenScheme = act("reopen");

export async function removeScheme(schemeId: string): Promise<void> {
  await send(`/schemes/${id(schemeId)}`, { method: "DELETE" });
}
