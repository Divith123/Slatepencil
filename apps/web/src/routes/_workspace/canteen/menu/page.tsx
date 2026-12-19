import { canDo, loadAccess } from "@/lib/auth/permissions";
import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { loadPage, PageOutput } from "@/lib/route/page";
import { redirect } from "@/lib/nav";

import { MenuView } from "../_components/menu/menu-view";
import { loadItems, loadPlans } from "../_lib/load";

/** The dishes the canteen sells, and the meal plans that pay for some of them. */
async function CanteenMenuPage() {
  const [access, items, plans] = await Promise.all([loadAccess(), loadItems(), loadPlans()]);
  if (!access || !canDo(access.permissions, "menus.view")) redirect("/canteen");

  return (
    <MenuView
      initialItems={items}
      initialPlans={plans}
      canEdit={canDo(access.permissions, "menus.edit")}
    />
  );
}

export const Route = createFileRoute("/_workspace/canteen/menu/")({
  ...workspaceScreen,
  loader: ({ params }) => loadPage(CanteenMenuPage, { params }),
  component: PageOutput,
});
