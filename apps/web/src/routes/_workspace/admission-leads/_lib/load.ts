import { readFromApi } from "@/lib/api/read";
import type { StageCounts } from "../../admissions/_lib/types";
import { PAGE_SIZE } from "./leads-api";
import type { Lead } from "./types";

/** The first page of leads, newest enquiry first, as the inbox opens. */
export const loadLeads = () =>
  readFromApi<{ leads: Lead[]; total: number; counts: StageCounts }>(
    `/v1/leads?stage=enquiry&sort=-enquired&limit=${PAGE_SIZE}`,
    (payload) => ({
      leads: (payload.leads as Lead[]) ?? [],
      total: Number(payload.total) || 0,
      counts: (payload.counts as StageCounts) ?? ({} as StageCounts),
    }),
    { leads: [], total: 0, counts: {} as StageCounts },
  );
