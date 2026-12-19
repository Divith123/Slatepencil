import { createFileRoute } from "@tanstack/react-router";
import { loadPage, PageOutput } from "@/lib/route/page";
import { MessagesView } from "../../_components/messages/messages-view";
import { loadConversations } from "../../_lib/load";

/** The conversations between a parent and the school, and a way to start one. */
async function PortalMessagesPage() {
  return <MessagesView initial={await loadConversations()} />;
}

export const Route = createFileRoute("/portal/_shell/messages/")({
  loader: ({ params }) => loadPage(PortalMessagesPage, { params }),
  component: PageOutput,
});
