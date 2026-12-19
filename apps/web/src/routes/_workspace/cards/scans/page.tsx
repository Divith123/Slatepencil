import { canDo, loadAccess } from "@/lib/auth/permissions";
import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { loadPage, PageOutput } from "@/lib/route/page";
import { redirect } from "@/lib/nav";

import { ScansView } from "../_components/scan/scans-view";
import { loadScans } from "../_lib/load";

/** What was scanned at the doors today. */
async function CardsScansPage() {
  const [access, scans] = await Promise.all([loadAccess(), loadScans()]);
  if (!access || !canDo(access.permissions, "scans.view")) redirect("/dashboard");

  return <ScansView initial={scans} />;
}

export const Route = createFileRoute("/_workspace/cards/scans/")({
  ...workspaceScreen,
  loader: ({ params }) => loadPage(CardsScansPage, { params }),
  component: PageOutput,
});
