import { canDo, loadAccess } from "@/lib/auth/permissions";
import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { loadPage, PageOutput } from "@/lib/route/page";
import { redirect } from "@/lib/nav";

import { ResidentsView } from "../_components/residents/residents-view";
import { loadBuildings, loadStays } from "../_lib/load";

/** Who sleeps where now. */
async function HostelResidentsPage() {
  const [access, stays, buildings] = await Promise.all([
    loadAccess(),
    loadStays(),
    loadBuildings(),
  ]);
  if (!access || !canDo(access.permissions, "hostel.view")) redirect("/dashboard");

  return (
    <ResidentsView
      initial={stays}
      initialBuildings={buildings}
      canWrite={canDo(access.permissions, "hostel.edit")}
    />
  );
}

export const Route = createFileRoute("/_workspace/hostel/residents/")({
  ...workspaceScreen,
  loader: ({ params }) => loadPage(HostelResidentsPage, { params }),
  component: PageOutput,
});
