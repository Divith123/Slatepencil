import { canDo, loadAccess } from "@/lib/auth/permissions";
import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { loadPage, PageOutput } from "@/lib/route/page";
import { redirect } from "@/lib/nav";

import { EnrolmentsView } from "../_components/plans/enrolments-view";
import { loadEnrolments, loadToday } from "../_lib/load";

/** The meal plans people have taken. */
async function CanteenPlansPage() {
  const [access, enrolments, today] = await Promise.all([
    loadAccess(),
    loadEnrolments(),
    loadToday(),
  ]);
  if (!access || !canDo(access.permissions, "canteen.view")) redirect("/dashboard");

  return (
    <EnrolmentsView
      initial={enrolments}
      today={today.day}
      canStart={canDo(access.permissions, "canteen.edit")}
      canCancel={canDo(access.permissions, "wallets.edit")}
    />
  );
}

export const Route = createFileRoute("/_workspace/canteen/plans/")({
  ...workspaceScreen,
  loader: ({ params }) => loadPage(CanteenPlansPage, { params }),
  component: PageOutput,
});
