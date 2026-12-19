import { canDo, loadAccess } from "@/lib/auth/permissions";
import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { loadPage, PageOutput } from "@/lib/route/page";
import { redirect } from "@/lib/nav";

import { getWorkspace } from "@/lib/workspace/current";
import { RoutesView } from "./_components/bus-routes/routes-view";
import { loadRoutes, loadVehicles } from "./_lib/load";

/** The roads the bus runs, with who sits on each. */
async function TransportPage() {
  const [workspace, access, routes, vehicles] = await Promise.all([
    getWorkspace(),
    loadAccess(),
    loadRoutes(),
    loadVehicles(),
  ]);
  if (!access || !canDo(access.permissions, "transport.view")) redirect("/dashboard");

  return (
    <RoutesView
      initial={routes}
      vehicles={vehicles.map((one) => ({ id: one.id, name: one.name }))}
      currency={workspace?.currency ?? "INR"}
      canWrite={canDo(access.permissions, "transport.edit")}
      canDelete={canDo(access.permissions, "transport.delete")}
    />
  );
}

export const Route = createFileRoute("/_workspace/transport/")({
  ...workspaceScreen,
  loader: ({ params }) => loadPage(TransportPage, { params }),
  component: PageOutput,
});
