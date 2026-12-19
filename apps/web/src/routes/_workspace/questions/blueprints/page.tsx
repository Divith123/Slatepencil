import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { loadPage, PageOutput } from "@/lib/route/page";
import { requireReadyWorkspace } from "@/lib/workspace/gate";
import { BlueprintsView } from "../_components/blueprints/blueprints-view";
import { loadBlueprints, loadSubjects, requireQuestionAccess } from "../_lib/load";

/** The blueprints papers are drawn by. */
async function BlueprintsPage() {
  const [, access, subjects, blueprints] = await Promise.all([
    requireReadyWorkspace(),
    requireQuestionAccess(),
    loadSubjects(),
    loadBlueprints(),
  ]);

  return <BlueprintsView blueprints={blueprints} subjects={subjects} canEdit={access.canEdit} />;
}

export const Route = createFileRoute("/_workspace/questions/blueprints/")({
  ...workspaceScreen,
  loader: ({ params }) => loadPage(BlueprintsPage, { params }),
  component: PageOutput,
});
