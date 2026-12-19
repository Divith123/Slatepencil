import { canDo, loadAccess } from "@/lib/auth/permissions";
import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { loadPage, PageOutput } from "@/lib/route/page";
import { redirect } from "@/lib/nav";

import { BuildingsView } from "./_components/buildings/buildings-view";
import { loadBuildings } from "./_lib/load";

/** The hostel as built: its buildings, and the rooms and beds in each. */
async function HostelPage() {
  const [access, buildings] = await Promise.all([loadAccess(), loadBuildings()]);
  if (!access || !canDo(access.permissions, "hostel.view")) redirect("/dashboard");

  return (
    <BuildingsView
      initial={buildings}
      canWrite={canDo(access.permissions, "hostel.edit")}
      canDelete={canDo(access.permissions, "hostel.delete")}
    />
  );
}

export const Route = createFileRoute("/_workspace/hostel/")({
  ...workspaceScreen,
  loader: ({ params }) => loadPage(HostelPage, { params }),
  component: PageOutput,
});
