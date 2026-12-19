import { canDo, loadAccess } from "@/lib/auth/permissions";
import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { loadPage, PageOutput } from "@/lib/route/page";
import { redirect } from "@/lib/nav";

import { TodayView } from "./_components/today/today-view";
import { loadToday } from "./_lib/load";

/** The gate today: who is inside, and handing a child over. */
async function GatePage() {
  const [access, today] = await Promise.all([loadAccess(), loadToday()]);
  if (!access || !canDo(access.permissions, "gate.view")) redirect("/dashboard");

  return <TodayView initial={today} canWrite={canDo(access.permissions, "gate.edit")} />;
}

export const Route = createFileRoute("/_workspace/gate/")({
  ...workspaceScreen,
  loader: ({ params }) => loadPage(GatePage, { params }),
  component: PageOutput,
});
