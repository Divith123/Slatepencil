import { canDo, loadAccess } from "@/lib/auth/permissions";
import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { loadPage, PageOutput } from "@/lib/route/page";
import { redirect } from "@/lib/nav";

import { LogView } from "../_components/log-view";
import { loadLog } from "../_lib/load";

/** The canteen's log. */
async function CanteenLogPage() {
  const [access, log] = await Promise.all([loadAccess(), loadLog()]);
  if (!access || !canDo(access.permissions, "wallets.view")) redirect("/canteen");

  return <LogView initial={log} />;
}

export const Route = createFileRoute("/_workspace/canteen/log/")({
  ...workspaceScreen,
  loader: ({ params }) => loadPage(CanteenLogPage, { params }),
  component: PageOutput,
});
