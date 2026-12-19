import { canDo, loadAccess } from "@/lib/auth/permissions";
import { redirect } from "@/lib/nav";

import type {
  ConversationCountsDto,
  ConversationDetailDto,
  ConversationListDto,
} from "@/lib/domain/messages";

import { readFromApi } from "@/lib/api/read";
import { requireReadyWorkspace } from "@/lib/workspace/gate";
import { PAGE_SIZE } from "./messages-api";

const NO_COUNTS: ConversationCountsDto = { unread: 0, unassigned: 0, open: 0, mine: 0 };

/** The first page of conversations the viewer may see, the newest first. */
export const loadConversations = () =>
  readFromApi<ConversationListDto>(
    `/v1/messages?limit=${PAGE_SIZE}`,
    (payload) => ({
      conversations: (payload.conversations as ConversationListDto["conversations"]) ?? [],
      total: Number(payload.total) || 0,
      counts: (payload.counts as ConversationCountsDto) ?? NO_COUNTS,
    }),
    { conversations: [], total: 0, counts: NO_COUNTS },
  );

/** One conversation; null when it is not this institution's, or not the viewer's to see. */
export const loadConversation = (id: string) =>
  readFromApi<ConversationDetailDto | null>(
    `/v1/messages/${encodeURIComponent(id)}`,
    (payload) => (payload.conversation as ConversationDetailDto) ?? null,
    null,
  );

/** What every page of the module needs before it loads: the workspace is ready, and the rights. */
export async function openModule() {
  const [, access] = await Promise.all([requireReadyWorkspace(), loadAccess()]);
  if (!access || !canDo(access.permissions, "messages.view")) redirect("/dashboard");
  return { canEdit: canDo(access.permissions, "messages.edit") };
}
