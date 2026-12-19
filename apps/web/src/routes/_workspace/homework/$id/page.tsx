import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { loadPage, PageOutput } from "@/lib/route/page";
import { requireReadyWorkspace } from "@/lib/workspace/gate";
import { requireHomeworkAccess } from "../_lib/load";
import { HomeworkPage } from "./_components/homework-page";

/** One assignment on a page of its own: who it reaches and what has come in from each. */
async function HomeworkRoute({ params }: { params: Promise<{ id: string }> }) {
  // The readiness check only decides where to send the person; the data does not wait for it.
  const [, , { id }] = await Promise.all([
    requireReadyWorkspace(),
    requireHomeworkAccess(),
    params,
  ]);

  return <HomeworkPage homeworkId={id} />;
}

export const Route = createFileRoute("/_workspace/homework/$id/")({
  ...workspaceScreen,
  loader: ({ params }) => loadPage(HomeworkRoute, { params }),
  component: PageOutput,
});
