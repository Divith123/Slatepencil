import { canDo, loadAccess } from "@/lib/auth/permissions";
import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { loadPage, PageOutput } from "@/lib/route/page";
import { redirect } from "@/lib/nav";

import { RollCallView } from "../_components/roll-call/roll-call-view";
import { loadBuildings, loadRollCall } from "../_lib/load";

/** Tonight's roll: who is present, absent, on leave or not yet recorded. */
async function HostelRollCallPage() {
  const [access, roll, buildings] = await Promise.all([
    loadAccess(),
    loadRollCall(),
    loadBuildings(),
  ]);
  if (!access || !canDo(access.permissions, "hostel.view")) redirect("/dashboard");

  return (
    <RollCallView
      initial={roll}
      buildings={buildings}
      canWrite={canDo(access.permissions, "hostel.edit")}
    />
  );
}

export const Route = createFileRoute("/_workspace/hostel/roll-call/")({
  ...workspaceScreen,
  loader: ({ params }) => loadPage(HostelRollCallPage, { params }),
  component: PageOutput,
});
