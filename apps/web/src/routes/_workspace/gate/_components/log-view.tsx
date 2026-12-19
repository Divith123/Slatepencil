import {
  GATE_EVENT_KINDS,
  GATE_EVENT_LABELS,
  type GateEventDto,
  type GateEventKind,
} from "@/lib/domain/gate";

import { EventLogView } from "@/routes/_components/records/event-log-view";
import { fetchLog } from "../_lib/gate-api";

const PAGE = 50;

/** The colour of each kind of line, so the ones that matter stand out when the log is scanned. */
const COLOR: Record<GateEventKind, "gray" | "green" | "amber" | "red" | "sky"> = {
  "visit.in": "sky",
  "visit.out": "gray",
  "pass.issued": "gray",
  "pass.used": "sky",
  "pass.cancelled": "gray",
  "release.released": "green",
  "release.held": "amber",
  "release.refused": "red",
  "release.resolved": "amber",
  "release.returned": "green",
  "permission.added": "gray",
  "permission.revoked": "red",
};

/** The security log of the gate: everything that was done, newest first, and by whom. */
export function LogView({ initial }: { initial: { events: GateEventDto[]; total: number } }) {
  return (
    <EventLogView<GateEventKind>
      name="Gate log"
      storageKey="gate-log"
      initial={{ items: initial.events, total: initial.total }}
      kinds={GATE_EVENT_KINDS}
      labels={GATE_EVENT_LABELS}
      colors={COLOR}
      emptyDescription="Everything the gate does is written here, as it happens, and cannot be changed or removed."
      fetchPage={async (kind, offset, signal) => {
        const page = await fetchLog({ kind: kind === "" ? undefined : kind }, offset, PAGE, signal);
        return { items: page.events, total: page.total };
      }}
    />
  );
}
