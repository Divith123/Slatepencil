import { canDo, loadAccess } from "@/lib/auth/permissions";
import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { loadPage, PageOutput } from "@/lib/route/page";
import { redirect } from "@/lib/nav";

import { LeaveView } from "./_components/views/leave-view";
import { MyView } from "./_components/views/my-view";
import { loadLeaveRequests, loadLeaveTypes, loadMyPayroll } from "./_lib/load";

/**
 * The landing page of Payroll. The office sees the leave asks to decide; everyone else sees their
 * own pay alone, which is the whole module for them.
 */
async function PayrollPage() {
  const access = await loadAccess();
  if (!access) redirect("/dashboard");
  if (!canDo(access.permissions, "payroll.view")) {
    const mine = await loadMyPayroll();
    if (!mine) redirect("/dashboard");
    return <MyView initial={mine} today={mine.today} />;
  }

  const [types, requests] = await Promise.all([loadLeaveTypes(), loadLeaveRequests()]);

  return (
    <LeaveView
      initialTypes={types.types}
      initialRequests={requests.requests}
      canEdit={canDo(access.permissions, "payroll.edit")}
    />
  );
}

export const Route = createFileRoute("/_workspace/payroll/")({
  ...workspaceScreen,
  loader: ({ params }) => loadPage(PayrollPage, { params }),
  component: PageOutput,
});
