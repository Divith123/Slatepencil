import { canDo, loadAccess } from "@/lib/auth/permissions";
import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { loadPage, PageOutput } from "@/lib/route/page";
import { redirect } from "@/lib/nav";

import { VehiclesView } from "../_components/vehicles/vehicles-view";
import { loadVehicles } from "../_lib/load";

/** The fleet: every bus, van and car the school runs. */
async function TransportVehiclesPage() {
  const [access, vehicles] = await Promise.all([loadAccess(), loadVehicles()]);
  if (!access || !canDo(access.permissions, "transport.view")) redirect("/dashboard");

  return (
    <VehiclesView
      initial={vehicles}
      canWrite={canDo(access.permissions, "transport.edit")}
      canDelete={canDo(access.permissions, "transport.delete")}
    />
  );
}

export const Route = createFileRoute("/_workspace/transport/vehicles/")({
  ...workspaceScreen,
  loader: ({ params }) => loadPage(TransportVehiclesPage, { params }),
  component: PageOutput,
});
