import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { anySearch, loadPage, PageOutput } from "@/lib/route/page";
import { notFound } from "@/lib/nav";

import { ConversationPage } from "../_components/conversation-page";
import { loadConversation, openModule } from "../_lib/load";
import { loadMembers } from "@/lib/directory/members";

/** One conversation on a page of its own: the messages, and how each was delivered. */
async function ConversationRoute({
  params,
  searchParams,
}: {
  params: Promise<{ id: string }>;
  searchParams: Promise<{ tab?: string }>;
}) {
  const [access, { id }, { tab }] = await Promise.all([openModule(), params, searchParams]);
  const conversation = await loadConversation(id);
  if (!conversation) notFound();
  const members = conversation.canManage ? await loadMembers() : [];

  return (
    <ConversationPage
      initial={conversation}
      members={members}
      initialTab={tab}
      canEdit={access.canEdit}
    />
  );
}

export const Route = createFileRoute("/_workspace/messages/$id/")({
  ...workspaceScreen,
  validateSearch: anySearch,
  loaderDeps: ({ search }) => search,
  loader: ({ params, deps }) => loadPage(ConversationRoute, { params, search: deps }),
  component: PageOutput,
});
