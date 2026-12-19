import type { CaseDetailDto } from "@/lib/domain/workflows";

import { readFromApi } from "@/lib/api/read";

/** One request; null when it is not this institution's or not the viewer's to see. */
export const loadApproval = (id: string) =>
  readFromApi<CaseDetailDto | null>(
    `/v1/approvals/${encodeURIComponent(id)}`,
    (payload) => (payload.case as CaseDetailDto) ?? null,
    null,
  );
