import { createFileRoute } from "@tanstack/react-router";

import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";

import { loadQueuePage, QueuePage } from "../_components/queue/queue-page";

export const Route = createFileRoute("/_workspace/requests/mine/")({
  ...workspaceScreen,
  loader: () => loadQueuePage("mine"),
  component: RequestsPage,
});

function RequestsPage() {
  return <QueuePage data={Route.useLoaderData()} />;
}
