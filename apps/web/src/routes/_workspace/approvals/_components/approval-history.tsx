import { EVENT_LABEL, type CaseDetailDto } from "@/lib/domain/workflows";
import { Text } from "@repo/ui";

import { relativeTime } from "@/lib/time/dates";

/** Everything that happened to a request, oldest first, with who did it and what they said. */
export function ApprovalHistory({ events }: { events: CaseDetailDto["events"] }) {
  return (
    <ol
      aria-label="History"
      className={
        "slatepencil-li-s_none slatepencil-m_0 slatepencil-p_6 slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_4 slatepencil-ov-y_auto mdDown:slatepencil-p_4"
      }
    >
      {events.map((event) => (
        <li
          key={event.id}
          className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_0.5"}
        >
          <Text weight="medium">
            {EVENT_LABEL[event.kind]}
            {event.stepName ? ` · ${event.stepName}` : ""}
          </Text>
          <Text color="secondary">{`${event.actorName} ${relativeTime(event.at)}`}</Text>
          {event.note ? (
            <Text color="secondary" className={"slatepencil-white-space_pre-wrap"}>
              {event.note}
            </Text>
          ) : null}
        </li>
      ))}
    </ol>
  );
}
