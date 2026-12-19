import { useMemo } from "react";

import { IconCash, IconTag, IconUser, IconWallet, Tag, Text } from "@repo/ui";

import { DataGrid } from "@/routes/_components/data-grid/data-grid";
import type { GridColumn } from "@/routes/_components/data-grid/grid-types";
import { useTerms } from "@/lib/institution/terms-context";
import { useMoney } from "@/lib/format/currency-context";
import type { WalletRow } from "../../_lib/rows";

/** The wallets as a table: whose, what they hold, and any limit on a day's spending. */
export function WalletsTable({
  wallets,
  total,
  pending,
  openId,
  onOpen,
  onEndReached,
}: {
  wallets: WalletRow[];
  total: number;
  pending: boolean;
  openId: string | null;
  onOpen: (id: string) => void;
  onEndReached: () => void;
}) {
  const terms = useTerms();
  const money = useMoney();
  const columns = useMemo<GridColumn<WalletRow>[]>(
    () => [
      {
        id: "who",
        label: terms.person.one,
        icon: <IconUser />,
        width: 220,
        primary: true,
        render: (wallet) => <Text weight="medium">{wallet.name}</Text>,
      },
      {
        id: "number",
        label: terms.idNumber,
        icon: <IconTag />,
        width: 120,
        tone: "secondary",
        render: (wallet) => <Text color="secondary">{wallet.admissionNumber || "—"}</Text>,
      },
      {
        id: "group",
        label: terms.group.one,
        icon: <IconUser />,
        width: 120,
        tone: "secondary",
        render: (wallet) => <Text color="secondary">{wallet.className || "—"}</Text>,
      },
      {
        id: "balance",
        label: "Balance",
        icon: <IconWallet />,
        width: 130,
        render: (wallet) => (
          <Text weight="medium" color={wallet.balance === 0 ? "tertiary" : "primary"}>
            {money(wallet.balance)}
          </Text>
        ),
      },
      {
        id: "spent",
        label: "Spent today",
        icon: <IconCash />,
        width: 130,
        render: (wallet) => <Text>{wallet.spentToday > 0 ? money(wallet.spentToday) : "—"}</Text>,
      },
      {
        id: "limit",
        label: "Daily limit",
        icon: <IconCash />,
        width: 130,
        render: (wallet) =>
          wallet.dailyLimit === null ? (
            <Text color="tertiary">None</Text>
          ) : (
            <Tag color="gray">{money(wallet.dailyLimit)}</Tag>
          ),
      },
    ],
    [terms, money],
  );

  return (
    <DataGrid
      label="Wallets"
      storageKey="canteen-wallets"
      columns={columns}
      rows={wallets}
      rowName={(wallet) => wallet.name}
      openId={openId}
      onOpen={onOpen}
      onEndReached={onEndReached}
      pending={pending}
      total={total}
      noun={total === 1 ? "wallet" : "wallets"}
    />
  );
}
