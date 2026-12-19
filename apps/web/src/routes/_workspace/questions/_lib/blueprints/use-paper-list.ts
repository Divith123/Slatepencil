import type { PaperDrawListDto } from "@/lib/domain/questions";

import { usePagedList } from "@/lib/lists/paged-list";
import { fetchPapers } from "./blueprints-api";

/** The drawn papers on screen, narrowed by subject, a page at a time. */
export function usePaperList(initial: PaperDrawListDto) {
  const list = usePagedList({
    initial: { items: initial.papers, total: initial.total },
    defaultFilters: { subjectId: "" },
    fetchPage: fetchPapers,
    failure: "The papers could not be loaded.",
  });
  return { ...list, papers: list.items };
}
