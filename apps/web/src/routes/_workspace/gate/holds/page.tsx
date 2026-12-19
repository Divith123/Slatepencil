import { canDo, loadAccess } from "@/lib/auth/permissions";
import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { loadPage, PageOutput } from "@/lib/route/page";
import { redirect } from "@/lib/nav";

import { HandoversView } from "../_components/handovers/handovers-view";
import { loadHandovers, loadHolds } from "../_lib/load";

/** The holds waiting for a supervisor, and what was handed over today. */
async function GateHandoversPage() {
  const [access, holds, today] = await Promise.all([loadAccess(), loadHolds(), loadHandovers()]);
  if (!access || !canDo(access.permissions, "gate.view")) redirect("/dashboard");

  return (
    <HandoversView
      initialHolds={holds}
      initialToday={today}
      canGate={canDo(access.permissions, "gate.edit")}
      canDecide={canDo(access.permissions, "pickups.edit")}
    />
  );
}

export const Route = createFileRoute("/_workspace/gate/holds/")({
  ...workspaceScreen,
  loader: ({ params }) => loadPage(GateHandoversPage, { params }),
  component: PageOutput,
});
