import { canDo, loadAccess } from "@/lib/auth/permissions";
import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { loadPage, PageOutput } from "@/lib/route/page";
import { redirect } from "@/lib/nav";

import { PermissionsView } from "../_components/pickups/permissions-view";
import { loadPermissions } from "../_lib/load";

/**
 * Who may, and who may not, collect each child. The gate's own frame only asks for `gate.view`, so
 * this page asks for `pickups.view` itself: the gate officer works the gate, and does not manage
 * who may collect a child.
 */
async function GatePickupsPage() {
  const [access, permissions] = await Promise.all([loadAccess(), loadPermissions()]);
  if (!access || !canDo(access.permissions, "pickups.view")) redirect("/gate");

  return (
    <PermissionsView initial={permissions} canWrite={canDo(access.permissions, "pickups.edit")} />
  );
}

export const Route = createFileRoute("/_workspace/gate/pickups/")({
  ...workspaceScreen,
  loader: ({ params }) => loadPage(GatePickupsPage, { params }),
  component: PageOutput,
});
