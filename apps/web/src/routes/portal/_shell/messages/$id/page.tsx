import { createFileRoute } from "@tanstack/react-router";
import { loadPage, PageOutput } from "@/lib/route/page";
import { notFound } from "@/lib/nav";

import { ConversationView } from "../../../_components/messages/conversation-view";
import { loadConversation } from "../../../_lib/load";

/** One conversation with the school: its messages, a box to answer, and any message to confirm. */
async function PortalConversationPage({ params }: { params: Promise<{ id: string }> }) {
  const conversation = await loadConversation((await params).id);
  if (!conversation) notFound();
  return <ConversationView initial={conversation} />;
}

export const Route = createFileRoute("/portal/_shell/messages/$id/")({
  loader: ({ params }) => loadPage(PortalConversationPage, { params }),
  component: PageOutput,
});
