import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { loadPage, PageOutput } from "@/lib/route/page";
import { ConversationsView } from "./_components/conversations-view";
import { loadConversations, openModule } from "./_lib/load";

/** The inbox: conversations with the families of the institution's students. */
async function MessagesPage() {
  const [access, initial] = await Promise.all([openModule(), loadConversations()]);
  return <ConversationsView initial={initial} canEdit={access.canEdit} />;
}

export const Route = createFileRoute("/_workspace/messages/")({
  ...workspaceScreen,
  loader: ({ params }) => loadPage(MessagesPage, { params }),
  component: PageOutput,
});
