import { canDo, loadAccess } from "@/lib/auth/permissions";
import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { loadPage, PageOutput } from "@/lib/route/page";
import { redirect } from "@/lib/nav";

import { LogView } from "../_components/log-view";
import { loadLog } from "../_lib/load";

/** The log of the cards. */
async function CardsLogPage() {
  const [access, log] = await Promise.all([loadAccess(), loadLog()]);
  if (!access) redirect("/dashboard");
  if (!canDo(access.permissions, "cards.view")) redirect("/cards/scan");

  return <LogView initial={log} />;
}

export const Route = createFileRoute("/_workspace/cards/log/")({
  ...workspaceScreen,
  loader: ({ params }) => loadPage(CardsLogPage, { params }),
  component: PageOutput,
});
