import { canDo, loadAccess } from "@/lib/auth/permissions";
import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { loadPage, PageOutput } from "@/lib/route/page";
import { redirect } from "@/lib/nav";

import { WalletsView } from "../_components/wallets/wallets-view";
import { loadWallets } from "../_lib/load";
import { walletRow } from "../_lib/rows";

/** The wallets: what each student holds and how it has moved. */
async function CanteenWalletsPage() {
  const [access, wallets] = await Promise.all([loadAccess(), loadWallets()]);
  if (!access || !canDo(access.permissions, "canteen.view")) redirect("/dashboard");

  return (
    <WalletsView
      initial={{ ...wallets, wallets: wallets.wallets.map(walletRow) }}
      canAddMoney={canDo(access.permissions, "canteen.edit")}
      canManage={canDo(access.permissions, "wallets.edit")}
    />
  );
}

export const Route = createFileRoute("/_workspace/canteen/wallets/")({
  ...workspaceScreen,
  loader: ({ params }) => loadPage(CanteenWalletsPage, { params }),
  component: PageOutput,
});
