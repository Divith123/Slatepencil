import { useMemo } from "react";

import {
  IconCash,
  IconClock,
  IconForkKnife,
  IconReceipt,
  IconTag,
  IconUser,
  Tag,
  Text,
} from "@repo/ui";

import type { OrderDto } from "@/lib/domain/canteen";

import { DataGrid } from "@/routes/_components/data-grid/data-grid";
import type { GridColumn } from "@/routes/_components/data-grid/grid-types";
import { useTerms } from "@/lib/institution/terms-context";
import { useMoney } from "@/lib/format/currency-context";
import { clockOf } from "@/lib/time/stamps";

/** What an order was, in one line: `2 × Dal rice, Tea`. */
const orderSummary = (order: OrderDto): string =>
  order.lines.map((line) => (line.qty > 1 ? `${line.qty} × ${line.name}` : line.name)).join(", ");

/** The orders of a day as a table: the number on the slip, who, what, how much, and where it stands. */
export function OrdersTable({
  orders,
  total,
  pending,
  openId,
  onOpen,
  onEndReached,
}: {
  orders: OrderDto[];
  total: number;
  pending: boolean;
  openId: string | null;
  onOpen: (id: string) => void;
  onEndReached: () => void;
}) {
  const terms = useTerms();
  const money = useMoney();
  const columns = useMemo<GridColumn<OrderDto>[]>(
    () => [
      {
        id: "number",
        label: "Order",
        icon: <IconReceipt />,
        width: 90,
        primary: true,
        render: (order) => <Text weight="medium">{`No. ${order.number}`}</Text>,
      },
      {
        id: "at",
        label: "Time",
        icon: <IconClock />,
        width: 80,
        render: (order) => <Text>{clockOf(order.at)}</Text>,
      },
      {
        id: "who",
        label: terms.person.one,
        icon: <IconUser />,
        width: 180,
        render: (order) => <Text>{order.studentName}</Text>,
      },
      {
        id: "items",
        label: "What",
        icon: <IconForkKnife />,
        width: 280,
        tone: "secondary",
        render: (order) => <Text color="secondary">{orderSummary(order)}</Text>,
      },
      {
        id: "total",
        label: "Charged",
        icon: <IconCash />,
        width: 110,
        render: (order) => (
          <Text color={order.status === "refunded" ? "tertiary" : "primary"}>
            {order.total === 0 ? "Paid by plan" : money(order.total)}
          </Text>
        ),
      },
      {
        id: "state",
        label: "Now",
        icon: <IconTag />,
        width: 110,
        render: (order) =>
          order.status === "refunded" ? (
            <Tag color="amber" weight="medium">
              Refunded
            </Tag>
          ) : (
            <Tag color="green" weight="medium">
              Paid
            </Tag>
          ),
      },
      {
        id: "by",
        label: "Taken by",
        icon: <IconUser />,
        width: 150,
        tone: "secondary",
        render: (order) => <Text color="secondary">{order.actorName || "—"}</Text>,
      },
    ],
    [terms, money],
  );

  return (
    <DataGrid
      label="Orders"
      storageKey="canteen-orders"
      columns={columns}
      rows={orders}
      rowName={(order) => `Order ${order.number}`}
      openId={openId}
      onOpen={onOpen}
      onEndReached={onEndReached}
      pending={pending}
      total={total}
      noun={total === 1 ? "order" : "orders"}
    />
  );
}
