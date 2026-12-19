import { useState } from "react";

import { Text } from "@repo/ui";

import { EmptyList } from "@/routes/_components/lists/states/empty-list";
import { ListFallback } from "@/routes/_components/lists/states/list-message";
import { useManagedList } from "@/routes/_components/lists/managed/use-managed-list";
import { RecordSearch } from "@/routes/_components/lists/controls/view-filters";
import {
  NewRecordButton,
  RecordListLayout,
  ViewName,
} from "@/routes/_components/records/layout/record-list-layout";
import { useMoney } from "@/lib/format/currency-context";
import type { Page } from "@/lib/lists/paged-list";
import { fetchWallets } from "../../_lib/canteen-api";
import { walletRow, type WalletRow } from "../../_lib/rows";
import { TopupDialog } from "./topup-dialog";
import { WalletPanel } from "./wallet-panel";
import { WalletsTable } from "./wallets-table";

type Panel = { kind: "wallet"; id: string } | null;

const PAGE = 100;
const DEFAULT_FILTERS = { q: "" };

async function fetchWalletPage(
  { q }: typeof DEFAULT_FILTERS,
  offset: number,
  signal: AbortSignal,
): Promise<Page<WalletRow>> {
  const page = await fetchWallets(q, offset, PAGE, signal);
  return { items: page.wallets.map(walletRow), total: page.total };
}

/** The wallets in use: what each holds, with the total the canteen owes in them. */
export function WalletsView({
  initial,
  canAddMoney,
  canManage,
}: {
  initial: { wallets: WalletRow[]; total: number; held: number };
  canAddMoney: boolean;
  canManage: boolean;
}) {
  const money = useMoney();
  const [adding, setAdding] = useState(false);
  const { list, panel, setPanel, shown, closePanel, items, total, empty, filtered } =
    useManagedList<WalletRow, Panel, typeof DEFAULT_FILTERS>({
      initial: { items: initial.wallets, total: initial.total },
      defaultFilters: DEFAULT_FILTERS,
      fetchPage: fetchWalletPage,
      failure: "The wallets could not be loaded.",
    });
  const open = shown?.kind === "wallet" ? items.find((one) => one.id === shown.id) : undefined;

  return (
    <RecordListLayout
      actions={
        canAddMoney ? (
          <NewRecordButton label="Add money" onClick={() => setAdding(true)} />
        ) : undefined
      }
      empty={
        empty ? (
          <EmptyList
            title="No wallets yet"
            description="A wallet opens the first time money is added for someone. Add money here, or at the counter."
            actions={[canAddMoney && { label: "Add money", onClick: () => setAdding(true) }]}
          />
        ) : undefined
      }
      viewBar={{
        "aria-label": "Wallets view",
        start: <ViewName name="Wallets" count={total.toLocaleString("en-US")} />,
        details: filtered ? undefined : (
          <Text color="tertiary">{`${money(initial.held)} held in wallets`}</Text>
        ),
        end: (
          <RecordSearch
            label="Search wallets"
            value={list.searchText}
            onChange={list.setSearchText}
          />
        ),
      }}
      panel={{
        open: panel !== null,
        label: "Wallet",
        content:
          shown?.kind === "wallet" && open ? (
            <WalletPanel
              key={open.id}
              wallet={open}
              canAddMoney={canAddMoney}
              canManage={canManage}
              onChanged={() => void list.reload()}
              onClose={closePanel}
            />
          ) : null,
      }}
    >
      {items.length === 0 && !list.loading ? (
        <ListFallback error={list.error} noMatch="No wallet matches this search." />
      ) : (
        <WalletsTable
          wallets={items}
          total={total}
          pending={list.loading}
          openId={panel?.kind === "wallet" ? panel.id : null}
          onOpen={(id) => setPanel({ kind: "wallet", id })}
          onEndReached={list.loadMore}
        />
      )}
      <TopupDialog
        open={adding}
        pupil={null}
        onClose={() => setAdding(false)}
        onDone={() => {
          setAdding(false);
          void list.reload();
        }}
      />
    </RecordListLayout>
  );
}
