import { usePagedList } from "@/lib/lists/paged-list";
import { fetchApplicants } from "./admissions-api";
import type { Applicant, ApplicantQuery, StageCounts } from "./types";

const DEFAULT_FILTERS: Omit<ApplicantQuery, "q"> = { stage: "", classId: "", sort: "name" };

/** The applicants on screen, searched, filtered and sorted, a page at a time, with a count for each stage. */
export function useApplicantList(initial: {
  applicants: Applicant[];
  total: number;
  counts: StageCounts;
}) {
  const list = usePagedList({
    initial: { items: initial.applicants, total: initial.total, meta: initial.counts },
    defaultFilters: DEFAULT_FILTERS,
    fetchPage: fetchApplicants,
    failure: "The applicants could not be loaded.",
  });
  return { ...list, applicants: list.items, counts: list.meta ?? initial.counts };
}
