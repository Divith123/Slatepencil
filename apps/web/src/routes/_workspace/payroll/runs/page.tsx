import { canDo, loadAccess } from "@/lib/auth/permissions";
import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { loadPage, PageOutput } from "@/lib/route/page";
import { redirect } from "@/lib/nav";

import { RunsView } from "../_components/views/runs-view";
import { loadRuns } from "../_lib/load";

/** The pay runs page: the month prepared, signed by three hands, then posted. */
async function PayrollRunsPage() {
  const [access, runs] = await Promise.all([loadAccess(), loadRuns()]);
  if (!access) redirect("/dashboard");
  if (!canDo(access.permissions, "payroll.view")) redirect("/payroll");

  return (
    <RunsView
      canEdit={canDo(access.permissions, "payroll.edit")}
      initialRuns={runs.runs}
      currency={runs.currency}
    />
  );
}

export const Route = createFileRoute("/_workspace/payroll/runs/")({
  ...workspaceScreen,
  loader: ({ params }) => loadPage(PayrollRunsPage, { params }),
  component: PageOutput,
});
