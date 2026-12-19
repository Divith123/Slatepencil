import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { ChatView } from "./_components/chat-view";

function NewChatPage() {
  return <ChatView />;
}

export const Route = createFileRoute("/_workspace/ai/")({
  ...workspaceScreen,
  component: NewChatPage,
});
