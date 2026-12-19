import { SegmentedControl } from "@repo/ui";

import type { OrderDto } from "@/lib/domain/canteen";

import { EmptyList } from "@/routes/_components/lists/states/empty-list";
import { ListFallback } from "@/routes/_components/lists/states/list-message";
import { useManagedList } from "@/routes/_components/lists/managed/use-managed-list";
import { RecordListLayout, ViewName } from "@/routes/_components/records/layout/record-list-layout";
import type { Page } from "@/lib/lists/paged-list";
import { useFormatDate } from "@/lib/time/date-format-context";
import { fetchOrders } from "../../_lib/canteen-api";
import { OrderPanel } from "./order-panel";
import { OrdersTable } from "./orders-table";

type Panel = { kind: "order"; id: string } | null;

const PAGE = 100;
const DEFAULT_FILTERS = { q: "", status: "" };

async function fetchOrderPage(
  { status }: typeof DEFAULT_FILTERS,
  offset: number,
  signal: AbortSignal,
): Promise<Page<OrderDto>> {
  const page = await fetchOrders(
    { status: status === "refunded" ? "refunded" : status === "paid" ? "paid" : "" },
    offset,
    PAGE,
    signal,
  );
  return { items: page.orders, total: page.total };
}

/** Today's orders, with the ones given back kept in view, and a way to refund one for those who may. */
export function OrdersView({
  initial,
  canRefund,
}: {
  initial: { day: string; orders: OrderDto[]; total: number };
  canRefund: boolean;
}) {
  const formatDate = useFormatDate();
  const { list, panel, setPanel, shown, closePanel, items, total, empty } = useManagedList<
    OrderDto,
    Panel,
    typeof DEFAULT_FILTERS
  >({
    initial: { items: initial.orders, total: initial.total },
    defaultFilters: DEFAULT_FILTERS,
    fetchPage: fetchOrderPage,
    failure: "The orders could not be loaded.",
  });
  const open = shown?.kind === "order" ? items.find((one) => one.id === shown.id) : undefined;
  const status = list.query.status;

  return (
    <RecordListLayout
      empty={
        empty ? (
          <EmptyList
            title="No orders yet today"
            description="Each order taken at the counter shows here, with the number on its slip."
          />
        ) : undefined
      }
      viewBar={{
        "aria-label": "Orders view",
        start: (
          <ViewName
            name={`Orders, ${initial.day ? formatDate(initial.day) : "today"}`}
            count={total.toLocaleString("en-US")}
          />
        ),
        details: (
          <SegmentedControl
            aria-label="Which orders"
            value={status === "" ? "all" : status}
            onValueChange={(next) => list.setFilter("status", next === "all" ? "" : next)}
            options={[
              { value: "all", label: "All" },
              { value: "paid", label: "Paid" },
              { value: "refunded", label: "Refunded" },
            ]}
          />
        ),
      }}
      panel={{
        open: panel !== null,
        label: "Order",
        content:
          shown?.kind === "order" && open ? (
            <OrderPanel
              key={`${open.id}-${open.status}`}
              order={open}
              canRefund={canRefund}
              onChanged={() => {
                void list.reload();
                closePanel();
              }}
              onClose={closePanel}
            />
          ) : null,
      }}
    >
      {items.length === 0 && !list.loading ? (
        <ListFallback error={list.error} noMatch="No orders of that kind today." />
      ) : (
        <OrdersTable
          orders={items}
          total={total}
          pending={list.loading}
          openId={panel?.kind === "order" ? panel.id : null}
          onOpen={(id) => setPanel({ kind: "order", id })}
          onEndReached={list.loadMore}
        />
      )}
    </RecordListLayout>
  );
}
