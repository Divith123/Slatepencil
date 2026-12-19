import {
  CARD_EVENT_KINDS,
  CARD_EVENT_LABELS,
  type CardEventDto,
  type CardEventKind,
} from "@/lib/domain/cards";

import { EventLogView } from "@/routes/_components/records/event-log-view";
import { fetchLog } from "../_lib/cards-api";

const PAGE = 50;

/** The colour of each kind of line: red for a card withdrawn, amber for a change to what cards open. */
const COLOR: Record<CardEventKind, "gray" | "green" | "amber" | "red" | "sky"> = {
  "card.issued": "green",
  "card.replaced": "amber",
  "card.revoked": "red",
  "card.access": "amber",
  "card.printed": "sky",
  "template.saved": "gray",
  "template.retired": "gray",
  "zone.saved": "gray",
  "zone.retired": "gray",
};

/** The log of the cards: issued, replaced, withdrawn, printed and changed, newest first, and by whom. */
export function LogView({ initial }: { initial: { events: CardEventDto[]; total: number } }) {
  return (
    <EventLogView<CardEventKind>
      name="Cards log"
      storageKey="cards-log"
      initial={{ items: initial.events, total: initial.total }}
      kinds={CARD_EVENT_KINDS}
      labels={CARD_EVENT_LABELS}
      colors={COLOR}
      emptyDescription="Every card issued, replaced, withdrawn or printed, and every change to the doors and templates, is written here as it happens, and cannot be changed or removed."
      fetchPage={async (kind, offset, signal) => {
        const page = await fetchLog(kind, offset, PAGE, signal);
        return { items: page.events, total: page.total };
      }}
    />
  );
}
