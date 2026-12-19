import type {
  ConversationCountsDto,
  ConversationDetailDto,
  ConversationDto,
  ConversationListDto,
} from "@/lib/domain/messages";

import { apiArea } from "@/lib/api/client";
import { pageQuery, type Page } from "@/lib/lists/paged-list";
import type { ConversationFilters } from "./types";

export const PAGE_SIZE = 50;

const send = apiArea("/v1/messages", "Messages could not be reached.");

const json = (body: unknown) => JSON.stringify(body);
const id = encodeURIComponent;
const one = async (response: Response): Promise<ConversationDetailDto> =>
  ((await response.json()) as { conversation: ConversationDetailDto }).conversation;

export async function fetchConversations(
  query: ConversationFilters & { q: string },
  offset: number,
  signal?: AbortSignal,
): Promise<Page<ConversationDto, ConversationCountsDto>> {
  const response = await send(`?${pageQuery(query, PAGE_SIZE, offset)}`, { signal });
  const page = (await response.json()) as ConversationListDto;
  return { items: page.conversations, total: page.total, meta: page.counts };
}

export const startConversation = async (input: {
  studentId: string;
  subject: string;
  body: string;
  urgent: boolean;
  needsAcknowledgement: boolean;
}): Promise<ConversationDetailDto> => one(await send("", { method: "POST", body: json(input) }));

export const replyOnConversation = async (
  conversationId: string,
  input: { body: string; urgent: boolean; needsAcknowledgement: boolean },
): Promise<ConversationDetailDto> =>
  one(await send(`/${id(conversationId)}/messages`, { method: "POST", body: json(input) }));

const act = (action: "take" | "close" | "reopen") => async (conversationId: string) =>
  one(await send(`/${id(conversationId)}/${action}`, { method: "POST" }));

export const takeConversation = act("take");
export const closeConversation = act("close");
export const reopenConversation = act("reopen");

export const holdConversation = async (
  conversationId: string,
  memberIds: readonly string[],
): Promise<ConversationDetailDto> =>
  one(
    await send(`/${id(conversationId)}/participants`, {
      method: "PUT",
      body: json({ memberIds }),
    }),
  );

export async function markConversationRead(conversationId: string): Promise<void> {
  await send(`/${id(conversationId)}/read`, { method: "POST" });
}
