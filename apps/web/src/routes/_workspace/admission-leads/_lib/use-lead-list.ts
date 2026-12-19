import { usePagedList } from "@/lib/lists/paged-list";
import type { StageCounts } from "../../admissions/_lib/types";
import { fetchLeads } from "./leads-api";
import type { Lead, LeadQuery } from "./types";

const DEFAULT_FILTERS: Omit<LeadQuery, "q"> = {
  stage: "enquiry",
  classId: "",
  owner: "",
  source: "",
  overdue: "",
  sort: "-enquired",
};

/** The leads on screen, searched, filtered and sorted, a page at a time, with a count per stage. */
export function useLeadList(initial: { leads: Lead[]; total: number; counts: StageCounts }) {
  const list = usePagedList({
    initial: { items: initial.leads, total: initial.total, meta: initial.counts },
    defaultFilters: DEFAULT_FILTERS,
    fetchPage: fetchLeads,
    failure: "The leads could not be loaded.",
  });
  return { ...list, leads: list.items, counts: list.meta ?? initial.counts };
}
