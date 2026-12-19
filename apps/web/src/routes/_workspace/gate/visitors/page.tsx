import { canDo, loadAccess } from "@/lib/auth/permissions";
import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { loadPage, PageOutput } from "@/lib/route/page";
import { redirect } from "@/lib/nav";

import { VisitorsView } from "../_components/visitors/visitors-view";
import { loadVisits } from "../_lib/load";

/** The visitors inside, and everyone who came. */
async function GateVisitorsPage() {
  const [access, visits] = await Promise.all([loadAccess(), loadVisits()]);
  if (!access || !canDo(access.permissions, "gate.view")) redirect("/dashboard");

  return <VisitorsView initial={visits} canWrite={canDo(access.permissions, "gate.edit")} />;
}

export const Route = createFileRoute("/_workspace/gate/visitors/")({
  ...workspaceScreen,
  loader: ({ params }) => loadPage(GateVisitorsPage, { params }),
  component: PageOutput,
});
