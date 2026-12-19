import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { loadPage, PageOutput } from "@/lib/route/page";
import { ChatView } from "../_components/chat-view";

async function ChatPage({ params }: { params: Promise<{ id: string }> }) {
  const { id } = await params;

  return <ChatView key={id} threadId={id} />;
}

export const Route = createFileRoute("/_workspace/ai/$id/")({
  ...workspaceScreen,
  loader: ({ params }) => loadPage(ChatPage, { params }),
  component: PageOutput,
});
