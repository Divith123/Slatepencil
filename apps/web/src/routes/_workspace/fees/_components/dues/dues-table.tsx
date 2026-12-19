import { useMemo } from "react";

import { IconBankCard, IconCalendar, IconCash, IconSquareRoundedCheck, IconTag } from "@repo/ui";

import { DataGrid } from "@/routes/_components/data-grid/data-grid";
import type { GridColumn } from "@/routes/_components/data-grid/grid-types";
import { studentColumns } from "@/routes/_components/data-grid/columns/student-columns";
import type { RowSelection } from "@/lib/lists/record-list";
import { lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";
import { useFormatDate } from "@/lib/time/date-format-context";
import { formatMoney } from "@/lib/domain/money";
import { fullName } from "@/routes/_components/data-grid/columns/person-name";
import { type DueRow } from "../../_lib/types";
import { DueStatusTag } from "../status-tag";

export function DuesTable({
  rows,
  total,
  currency,
  selection,
  openId,
  hasMore,
  onOpen,
  onEndReached,
  pending,
}: {
  rows: DueRow[];
  total: number;
  currency: string;
  selection: RowSelection;
  openId: string | null;
  hasMore: boolean;
  onOpen: (id: string) => void;
  onEndReached: () => void;
  /** The rows are being replaced by a search or filter. */
  pending?: boolean;
}) {
  const formatDate = useFormatDate();
  const terms = useTerms();
  const columns = useMemo<GridColumn<DueRow>[]>(
    () => [
      ...studentColumns<DueRow>(terms),
      {
        id: "billed",
        label: "Billed",
        icon: <IconBankCard />,
        width: 120,
        tone: "secondary",
        render: (row) => formatMoney(row.charged, currency),
      },
      {
        id: "paid",
        label: "Paid",
        icon: <IconSquareRoundedCheck />,
        width: 120,
        tone: "secondary",
        render: (row) => formatMoney(row.paid, currency),
      },
      {
        id: "balance",
        label: "Balance",
        icon: <IconCash />,
        width: 120,
        render: (row) => formatMoney(row.balance, currency),
      },
      {
        id: "nextDue",
        label: "Next due",
        icon: <IconCalendar />,
        width: 120,
        tone: "secondary",
        render: (row) => formatDate(row.nextDue),
      },
      {
        id: "status",
        label: "Status",
        icon: <IconTag />,
        width: 130,
        render: (row) => <DueStatusTag status={row.status} />,
      },
    ],
    [currency, terms, formatDate],
  );

  return (
    <DataGrid
      label="Dues"
      storageKey="fees-dues"
      columns={columns}
      rows={rows}
      rowName={fullName}
      selection={selection}
      selectLabel={`Select all ${lower(terms.person.many)}`}
      openId={openId}
      onOpen={onOpen}
      total={total}
      noun={lower(terms.person.many)}
      hasMore={hasMore}
      onEndReached={onEndReached}
      pending={pending}
    />
  );
}
