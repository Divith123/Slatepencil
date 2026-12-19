import type { AwardListDto } from "@/lib/domain/scholarships";

import { usePagedList } from "@/lib/lists/paged-list";
import { fetchAwards } from "./scholarships-api";
import type { AwardFilters } from "./types";

const NO_FILTERS = { status: "", schemeId: "" } satisfies AwardFilters;

/** The applications on screen, searched and narrowed, a page at a time. */
export function useAwardList(initial: AwardListDto) {
  const list = usePagedList({
    initial: { items: initial.awards, total: initial.total, meta: initial.counts },
    defaultFilters: NO_FILTERS,
    fetchPage: fetchAwards,
    failure: "The applications could not be loaded.",
  });
  return { ...list, awards: list.items, counts: list.meta ?? initial.counts };
}
