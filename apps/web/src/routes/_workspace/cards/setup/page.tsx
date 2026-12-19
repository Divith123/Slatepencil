import { canDo, loadAccess } from "@/lib/auth/permissions";
import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { loadPage, PageOutput } from "@/lib/route/page";
import { redirect } from "@/lib/nav";

import { SetupView } from "../_components/setup/setup-view";
import { loadTemplates, loadZones } from "../_lib/load";

/** The doors cards can open, and the templates they are made from. */
async function CardsSetupPage() {
  const [access, zones, templates] = await Promise.all([
    loadAccess(),
    loadZones(),
    loadTemplates(),
  ]);
  if (!access) redirect("/dashboard");
  if (!canDo(access.permissions, "cards.view")) redirect("/cards/scan");

  return (
    <SetupView
      initialZones={zones}
      initialTemplates={templates}
      canEdit={canDo(access.permissions, "cards.edit")}
    />
  );
}

export const Route = createFileRoute("/_workspace/cards/setup/")({
  ...workspaceScreen,
  loader: ({ params }) => loadPage(CardsSetupPage, { params }),
  component: PageOutput,
});
