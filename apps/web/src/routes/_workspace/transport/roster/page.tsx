import { canDo, loadAccess } from "@/lib/auth/permissions";
import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { loadPage, PageOutput } from "@/lib/route/page";
import { redirect } from "@/lib/nav";

import { RosterView } from "../_components/roster-view";
import { loadRoutes } from "../_lib/load";

/** Today's roll: who is waiting, on board, off or absent on each route. */
async function TransportRosterPage() {
  const [access, routes] = await Promise.all([loadAccess(), loadRoutes()]);
  if (!access || !canDo(access.permissions, "transport.view")) redirect("/dashboard");

  return (
    <RosterView
      routes={routes
        .filter((one) => one.active)
        .map((one) => ({ id: one.id, name: `${one.code}, ${one.name}` }))}
      canWrite={canDo(access.permissions, "transport.edit")}
    />
  );
}

export const Route = createFileRoute("/_workspace/transport/roster/")({
  ...workspaceScreen,
  loader: ({ params }) => loadPage(TransportRosterPage, { params }),
  component: PageOutput,
});
