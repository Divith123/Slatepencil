import type { ConversationListDto } from "@/lib/domain/messages";

import { usePagedList } from "@/lib/lists/paged-list";
import { fetchConversations } from "./messages-api";
import type { ConversationFilters } from "./types";

const NO_FILTERS = { scope: "", status: "", unread: "" } satisfies ConversationFilters;

/** The conversations on screen, searched and narrowed, a page at a time. */
export function useConversationList(initial: ConversationListDto) {
  const list = usePagedList({
    initial: { items: initial.conversations, total: initial.total, meta: initial.counts },
    defaultFilters: NO_FILTERS,
    fetchPage: fetchConversations,
    failure: "The conversations could not be loaded.",
  });
  return { ...list, conversations: list.items, counts: list.meta ?? initial.counts };
}
