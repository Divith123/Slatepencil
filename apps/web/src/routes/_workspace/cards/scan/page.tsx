import { canDo, loadAccess } from "@/lib/auth/permissions";
import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { loadPage, PageOutput } from "@/lib/route/page";
import { redirect } from "@/lib/nav";

import { ScanView } from "../_components/scan/scan-view";
import { loadDoors, loadScansToday } from "../_lib/load";

/** The scanner: scan a card at a door and see whether it opens. */
async function CardsScanPage() {
  const [access, doors, today] = await Promise.all([loadAccess(), loadDoors(), loadScansToday()]);
  if (!access || !canDo(access.permissions, "scans.edit")) redirect("/dashboard");

  return <ScanView doors={doors} initialToday={today} />;
}

export const Route = createFileRoute("/_workspace/cards/scan/")({
  ...workspaceScreen,
  loader: ({ params }) => loadPage(CardsScanPage, { params }),
  component: PageOutput,
});
