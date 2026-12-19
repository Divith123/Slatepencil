import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { loadPage, PageOutput } from "@/lib/route/page";
import { requireReadyWorkspace } from "@/lib/workspace/gate";
import { YearsView } from "./_components/list/years-view";
import { loadSuggestion, loadYears } from "./_lib/load";
import { requireWorkspaceSettings } from "../_lib/route";

/** The institution's academic years. Only those who run the institution may open it. */
async function AcademicYearsPage() {
  const [, , years, suggestion] = await Promise.all([
    requireReadyWorkspace(),
    requireWorkspaceSettings(),
    loadYears(),
    loadSuggestion(),
  ]);

  return <YearsView years={years} suggestion={suggestion} />;
}

export const Route = createFileRoute("/_workspace/settings/academic-years/")({
  ...workspaceScreen,
  loader: ({ params }) => loadPage(AcademicYearsPage, { params }),
  component: PageOutput,
});
