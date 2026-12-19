import { canDo, loadAccess } from "@/lib/auth/permissions";
import { redirect } from "@/lib/nav";

import type {
  AwardCountsDto,
  AwardDetailDto,
  AwardListDto,
  SchemeDto,
} from "@/lib/domain/scholarships";

import { readFromApi } from "@/lib/api/read";
import { requireReadyWorkspace } from "@/lib/workspace/gate";
import { PAGE_SIZE } from "./scholarships-api";

const NO_COUNTS: AwardCountsDto = { pending: 0, approved: 0, rejected: 0, revoked: 0, awarded: 0 };

/** The first page of applications, the newest change first, with how many stand where. */
export const loadAwards = (schemeId?: string) =>
  readFromApi<AwardListDto>(
    `/v1/scholarships/awards?limit=${PAGE_SIZE}${schemeId ? `&schemeId=${encodeURIComponent(schemeId)}` : ""}`,
    (payload) => ({
      awards: (payload.awards as AwardListDto["awards"]) ?? [],
      total: Number(payload.total) || 0,
      counts: (payload.counts as AwardCountsDto) ?? NO_COUNTS,
    }),
    { awards: [], total: 0, counts: NO_COUNTS },
  );

/** One application with what it took off which charges; null when it is not this institution's. */
export const loadAward = (id: string) =>
  readFromApi<AwardDetailDto | null>(
    `/v1/scholarships/awards/${encodeURIComponent(id)}`,
    (payload) => (payload.award as AwardDetailDto) ?? null,
    null,
  );

export const loadSchemes = () =>
  readFromApi<SchemeDto[]>(
    "/v1/scholarships/schemes",
    (payload) => (payload.schemes as SchemeDto[]) ?? [],
    [],
  );

export const loadScheme = (id: string) =>
  readFromApi<SchemeDto | null>(
    `/v1/scholarships/schemes/${encodeURIComponent(id)}`,
    (payload) => (payload.scheme as SchemeDto) ?? null,
    null,
  );

/** What the viewer may do with scholarships, or a redirect to the dashboard when they may not look. */
async function requireScholarshipAccess() {
  const access = await loadAccess();
  if (!access || !canDo(access.permissions, "scholarships.view")) redirect("/dashboard");
  return {
    canEdit: canDo(access.permissions, "scholarships.edit"),
    canDecide: canDo(access.permissions, "scholarships.delete"),
  };
}

/** What every page of the module needs before it loads: the workspace is ready, the rights, and the currency. */
export async function openModule() {
  const [{ workspace }, access] = await Promise.all([
    requireReadyWorkspace(),
    requireScholarshipAccess(),
  ]);
  return { access, currency: workspace.currency };
}
