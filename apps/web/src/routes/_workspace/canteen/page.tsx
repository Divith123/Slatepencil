import { canDo, loadAccess } from "@/lib/auth/permissions";
import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { loadPage, PageOutput } from "@/lib/route/page";
import { redirect } from "@/lib/nav";

import { CounterView } from "./_components/counter/counter-view";
import { loadMenuToday, loadToday } from "./_lib/load";

/** The canteen's counter: who is buying, what, and taking the payment from their wallet. */
async function CanteenPage() {
  const [access, menu, today] = await Promise.all([loadAccess(), loadMenuToday(), loadToday()]);
  if (!access || !canDo(access.permissions, "canteen.view")) redirect("/dashboard");

  return (
    <CounterView
      initialMenu={menu}
      initialToday={today}
      canWrite={canDo(access.permissions, "canteen.edit")}
    />
  );
}

export const Route = createFileRoute("/_workspace/canteen/")({
  ...workspaceScreen,
  loader: ({ params }) => loadPage(CanteenPage, { params }),
  component: PageOutput,
});
