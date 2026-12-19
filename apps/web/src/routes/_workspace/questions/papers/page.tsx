import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { loadPage, PageOutput } from "@/lib/route/page";
import { requireReadyWorkspace } from "@/lib/workspace/gate";
import { PaperListView } from "../_components/papers/paper-list-view";
import { loadPapers, loadSubjects, requireQuestionAccess } from "../_lib/load";

/** The papers drawn from blueprints. */
async function PapersPage() {
  const [, , subjects, initial] = await Promise.all([
    requireReadyWorkspace(),
    requireQuestionAccess(),
    loadSubjects(),
    loadPapers(),
  ]);

  return <PaperListView initial={initial} subjects={subjects} />;
}

export const Route = createFileRoute("/_workspace/questions/papers/")({
  ...workspaceScreen,
  loader: ({ params }) => loadPage(PapersPage, { params }),
  component: PageOutput,
});
