import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { loadPage, PageOutput } from "@/lib/route/page";
import { notFound, redirect } from "@/lib/nav";

import { requireReadyWorkspace } from "@/lib/workspace/gate";
import { StartYearPage } from "../../_components/start/start-year-page";
import { loadSetup, loadYear } from "../../_lib/load";
import { requireWorkspaceSettings } from "../../../_lib/route";
import { loadStudents } from "@/lib/directory/students";

/** Starting an upcoming academic year: where everyone goes, and what that adds up to. */
async function StartYearRoute({ params }: { params: Promise<{ id: string }> }) {
  const [, , { id }] = await Promise.all([
    requireReadyWorkspace(),
    requireWorkspaceSettings(),
    params,
  ]);
  const [year, setup, first] = await Promise.all([loadYear(id), loadSetup(), loadStudents()]);
  if (!year) notFound();
  // Only a year still to come can be started, and only while another is running to end.
  if (year.status !== "upcoming" || !setup?.current) redirect(`/settings/academic-years/${id}`);

  return <StartYearPage target={{ id: year.id, name: year.name }} setup={setup} first={first} />;
}

export const Route = createFileRoute("/_workspace/settings/academic-years/$id/start/")({
  ...workspaceScreen,
  loader: ({ params }) => loadPage(StartYearRoute, { params }),
  component: PageOutput,
});
