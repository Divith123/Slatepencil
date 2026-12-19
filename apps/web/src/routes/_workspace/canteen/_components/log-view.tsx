import {
  CANTEEN_EVENT_KINDS,
  CANTEEN_EVENT_LABELS,
  type CanteenEventDto,
  type CanteenEventKind,
} from "@/lib/domain/canteen";

import { EventLogView } from "@/routes/_components/records/event-log-view";
import { fetchLog } from "../_lib/canteen-api";

const PAGE = 50;

/** The colour of each kind of line: red for a sale refused, amber for money put right by hand. */
const COLOR: Record<CanteenEventKind, "gray" | "green" | "amber" | "red" | "sky"> = {
  "sale.blocked": "red",
  "order.refunded": "amber",
  "wallet.adjusted": "amber",
  "wallet.limit": "gray",
  "plan.enrolled": "green",
  "plan.cancelled": "gray",
  "diet.changed": "sky",
  "item.saved": "gray",
  "item.retired": "gray",
  "plan.saved": "gray",
  "plan.retired": "gray",
};

/** The canteen's log: sales refused, refunds, corrections and changes, newest first, and by whom. */
export function LogView({ initial }: { initial: { events: CanteenEventDto[]; total: number } }) {
  return (
    <EventLogView<CanteenEventKind>
      name="Canteen log"
      storageKey="canteen-log"
      initial={{ items: initial.events, total: initial.total }}
      kinds={CANTEEN_EVENT_KINDS}
      labels={CANTEEN_EVENT_LABELS}
      colors={COLOR}
      emptyDescription="Sales refused for a diet, refunds, corrections and changes to the menu are written here as they happen, and cannot be changed or removed."
      fetchPage={async (kind, offset, signal) => {
        const page = await fetchLog(kind, offset, PAGE, signal);
        return { items: page.events, total: page.total };
      }}
    />
  );
}
