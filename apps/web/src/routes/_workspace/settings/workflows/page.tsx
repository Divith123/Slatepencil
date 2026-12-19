import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { anySearch, loadPage, PageOutput } from "@/lib/route/page";
import { requireReadyWorkspace } from "@/lib/workspace/gate";
import { requireWorkspaceSettings } from "../_lib/route";
import { WorkflowsView } from "./_components/workflows-view";
import { loadCases, loadFlows } from "./_lib/load";

/** The flows an institution defines and the requests run through them. Only those who run it. */
async function WorkflowsPage({ searchParams }: { searchParams: Promise<{ tab?: string }> }) {
  const [, , flows, cases, { tab }] = await Promise.all([
    requireReadyWorkspace(),
    requireWorkspaceSettings(),
    loadFlows(),
    loadCases(),
    searchParams,
  ]);
  return <WorkflowsView flows={flows} cases={cases} initialTab={tab} />;
}

export const Route = createFileRoute("/_workspace/settings/workflows/")({
  ...workspaceScreen,
  validateSearch: anySearch,
  loaderDeps: ({ search }) => search,
  loader: ({ params, deps }) => loadPage(WorkflowsPage, { params, search: deps }),
  component: PageOutput,
});
