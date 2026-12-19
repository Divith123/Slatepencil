import type { RequestCountsDto, RequestDto } from "@/lib/domain/requests";

import { readFromApi } from "@/lib/api/read";
import { PAGE_SIZE, type Queue } from "./requests-api";

const NO_COUNTS: RequestCountsDto = { needsMe: 0, overdue: 0, escalated: 0, dueToday: 0 };

/** The first page of a queue, drawn on the server so the desk is there at once. */
export const loadQueue = (queue: Queue) =>
  readFromApi<{ requests: RequestDto[]; total: number; today: string }>(
    `/v1/requests?queue=${queue}&limit=${PAGE_SIZE}`,
    (payload) => ({
      requests: (payload.requests as RequestDto[]) ?? [],
      total: Number(payload.total) || 0,
      today: String(payload.today ?? ""),
    }),
    { requests: [], total: 0, today: "" },
  );

export const loadCounts = () =>
  readFromApi<RequestCountsDto>(
    "/v1/requests/counts",
    (payload) => ({
      needsMe: Number(payload.needsMe) || 0,
      overdue: Number(payload.overdue) || 0,
      escalated: Number(payload.escalated) || 0,
      dueToday: Number(payload.dueToday) || 0,
    }),
    NO_COUNTS,
  );
