import type { RecipientCountsDto } from "@/lib/domain/forms";

import { usePagedList } from "@/lib/lists/paged-list";
import { fetchRecipients } from "./forms-api";
import type { RecipientFilters } from "./types";

const EMPTY: RecipientCountsDto = {
  recipients: 0,
  reachable: 0,
  unreachable: 0,
  waiting: 0,
  answered: 0,
  given: 0,
  declined: 0,
  withdrawn: 0,
  renew: 0,
  erased: 0,
};

/** Who a form went to, a page at a time, asked for as soon as the tab opens. */
export function useRecipientList(formId: string) {
  const list = usePagedList({
    initial: { items: [], total: 0, meta: EMPTY },
    defaultFilters: { formId, state: "" } satisfies RecipientFilters,
    fetchPage: fetchRecipients,
    failure: "The recipients could not be loaded.",
    loadOnMount: true,
  });
  return { ...list, recipients: list.items, counts: list.meta ?? EMPTY };
}
