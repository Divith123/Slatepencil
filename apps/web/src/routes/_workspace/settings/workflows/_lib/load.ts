import type { CaseCountsDto, CaseListDto, FlowDto } from "@/lib/domain/workflows";

import { readFromApi } from "@/lib/api/read";

const NO_COUNTS: CaseCountsDto = { pending: 0, stalled: 0, approved: 0, rejected: 0 };

export const loadFlows = () =>
  readFromApi<FlowDto[]>(
    "/v1/workflows/flows",
    (payload) => (payload.flows as FlowDto[]) ?? [],
    [],
  );

export const loadFlow = (id: string) =>
  readFromApi<FlowDto | null>(
    `/v1/workflows/flows/${encodeURIComponent(id)}`,
    (payload) => (payload.flow as FlowDto) ?? null,
    null,
  );

/** The first page of requests, those that are stuck first. */
export const loadCases = () =>
  readFromApi<CaseListDto>(
    "/v1/workflows/cases?limit=100",
    (payload) => ({
      cases: (payload.cases as CaseListDto["cases"]) ?? [],
      total: Number(payload.total) || 0,
      counts: (payload.counts as CaseCountsDto) ?? NO_COUNTS,
    }),
    { cases: [], total: 0, counts: NO_COUNTS },
  );
