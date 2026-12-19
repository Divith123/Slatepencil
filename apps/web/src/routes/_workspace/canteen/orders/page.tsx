import { canDo, loadAccess } from "@/lib/auth/permissions";
import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { loadPage, PageOutput } from "@/lib/route/page";
import { redirect } from "@/lib/nav";

import { OrdersView } from "../_components/orders/orders-view";
import { loadOrders } from "../_lib/load";

/** The orders taken today. */
async function CanteenOrdersPage() {
  const [access, orders] = await Promise.all([loadAccess(), loadOrders()]);
  if (!access || !canDo(access.permissions, "canteen.view")) redirect("/dashboard");

  return <OrdersView initial={orders} canRefund={canDo(access.permissions, "wallets.edit")} />;
}

export const Route = createFileRoute("/_workspace/canteen/orders/")({
  ...workspaceScreen,
  loader: ({ params }) => loadPage(CanteenOrdersPage, { params }),
  component: PageOutput,
});
