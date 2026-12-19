import { canDo, loadAccess } from "@/lib/auth/permissions";
import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { loadPage, PageOutput } from "@/lib/route/page";
import { redirect } from "@/lib/nav";

import { TimeView } from "../_components/views/time-view";
import { loadStaffTime } from "../_lib/load";

/** The staff time page: one day of marks as a batch, and the week each person keeps. */
async function PayrollTimePage() {
  const [access, day] = await Promise.all([loadAccess(), loadStaffTime()]);
  if (!access) redirect("/dashboard");
  // The office tabs are for the payroll roles; anyone else lands back on their own pay.
  if (!canDo(access.permissions, "payroll.view")) redirect("/payroll");
  if (!day) redirect("/dashboard");

  return (
    <TimeView
      canEdit={canDo(access.permissions, "payroll.edit")}
      initialDate={day.date}
      today={day.today}
      initialMarks={day.marks}
    />
  );
}

export const Route = createFileRoute("/_workspace/payroll/time/")({
  ...workspaceScreen,
  loader: ({ params }) => loadPage(PayrollTimePage, { params }),
  component: PageOutput,
});
