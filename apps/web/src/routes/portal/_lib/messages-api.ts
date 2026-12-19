import type { PortalConversationDetailDto } from "@/lib/domain/messages";

import { apiArea } from "@/lib/api/client";

const send = apiArea("/v1/portal/messages", "Messages could not be reached.");

const id = encodeURIComponent;
const one = async (response: Response): Promise<PortalConversationDetailDto> =>
  ((await response.json()) as { conversation: PortalConversationDetailDto }).conversation;

export const startConversation = async (input: {
  childId: string;
  subject: string;
  body: string;
}): Promise<PortalConversationDetailDto> =>
  one(await send("", { method: "POST", body: JSON.stringify(input) }));

export const replyOnConversation = async (
  conversationId: string,
  body: string,
): Promise<PortalConversationDetailDto> =>
  one(
    await send(`/${id(conversationId)}/messages`, {
      method: "POST",
      body: JSON.stringify({ body }),
    }),
  );

export const acknowledgeMessage = async (
  conversationId: string,
  messageId: string,
): Promise<PortalConversationDetailDto> =>
  one(
    await send(`/${id(conversationId)}/messages/${id(messageId)}/acknowledge`, { method: "POST" }),
  );

export async function markConversationRead(conversationId: string): Promise<void> {
  await send(`/${id(conversationId)}/read`, { method: "POST" });
}
