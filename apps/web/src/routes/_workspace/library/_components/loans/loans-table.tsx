import { useMemo } from "react";

import {
  Button,
  IconBook,
  IconCalendar,
  IconCalendarTime,
  IconCash,
  IconTag,
  IconUser,
  Text,
} from "@repo/ui";

import { DataGrid } from "@/routes/_components/data-grid/data-grid";
import type { GridColumn } from "@/routes/_components/data-grid/grid-types";
import { formatMoney } from "@/lib/domain/money";
import type { Loan } from "../../_lib/types";
import { useFormatDate } from "@/lib/time/date-format-context";
import { LoanStatusTag } from "../loan-status-tag";

/** The loans as a table: who has what, when it is due, and what came back late. */
export function LoansTable({
  loans,
  total,
  openId,
  hasMore,
  canWrite,
  currency,
  onOpen,
  onReturn,
  onEndReached,
  pending,
}: {
  loans: Loan[];
  total: number;
  openId: string | null;
  hasMore: boolean;
  canWrite: boolean;
  currency: string;
  onOpen: (id: string) => void;
  onReturn: (loan: Loan) => void;
  onEndReached: () => void;
  pending?: boolean;
}) {
  const formatDate = useFormatDate();
  const columns = useMemo<GridColumn<Loan>[]>(
    () => [
      {
        id: "student",
        label: "Person",
        icon: <IconUser />,
        width: 180,
        primary: true,
        render: (loan) => <Text weight="medium">{loan.studentName}</Text>,
      },
      {
        id: "book",
        label: "Book",
        icon: <IconBook />,
        width: 220,
        tone: "secondary",
        render: (loan) => <Text color="secondary">{loan.bookTitle}</Text>,
      },
      {
        id: "issued",
        label: "Issued",
        icon: <IconCalendar />,
        width: 110,
        tone: "secondary",
        render: (loan) => <Text color="secondary">{formatDate(loan.issuedOn)}</Text>,
      },
      {
        id: "due",
        label: "Due",
        icon: <IconCalendarTime />,
        width: 110,
        render: (loan) => (
          <Text color={loan.status === "overdue" ? "danger" : "secondary"}>
            {formatDate(loan.dueOn)}
          </Text>
        ),
      },
      {
        id: "status",
        label: "Status",
        icon: <IconTag />,
        width: 90,
        render: (loan) => <LoanStatusTag status={loan.status} />,
      },
      {
        id: "fine",
        label: "Fine",
        icon: <IconCash />,
        width: 100,
        tone: "secondary",
        render: (loan) =>
          loan.fineAmount > 0 ? (
            <Text color="danger">{formatMoney(loan.fineAmount, currency)}</Text>
          ) : (
            <Text color="secondary">—</Text>
          ),
      },
      {
        id: "actions",
        label: "",
        icon: null,
        width: 110,
        locked: true,
        render: (loan) =>
          canWrite && loan.returnedOn === null ? (
            <Button size="sm" variant="outline" onClick={() => onReturn(loan)}>
              Take back
            </Button>
          ) : null,
      },
    ],
    [canWrite, currency, formatDate, onReturn],
  );

  return (
    <DataGrid
      label="Loans"
      storageKey="library-loans"
      columns={columns}
      rows={loans}
      rowName={(loan) => `${loan.studentName}, ${loan.bookTitle}`}
      openId={openId}
      onOpen={onOpen}
      total={total}
      noun={total === 1 ? "loan" : "loans"}
      hasMore={hasMore}
      onEndReached={onEndReached}
      pending={pending}
    />
  );
}
