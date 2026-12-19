import { canDo, loadAccess } from "@/lib/auth/permissions";
import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { loadPage, PageOutput } from "@/lib/route/page";
import { redirect } from "@/lib/nav";

import { LeaveView } from "../_components/leave/leave-view";
import { loadLeaves } from "../_lib/load";

/** Leave: asked for, waiting for a decision, approved or turned down. */
async function HostelLeavePage() {
  const [access, leaves] = await Promise.all([loadAccess(), loadLeaves()]);
  if (!access || !canDo(access.permissions, "hostel.view")) redirect("/dashboard");

  return <LeaveView initial={leaves} canWrite={canDo(access.permissions, "hostel.edit")} />;
}

export const Route = createFileRoute("/_workspace/hostel/leave/")({
  ...workspaceScreen,
  loader: ({ params }) => loadPage(HostelLeavePage, { params }),
  component: PageOutput,
});
