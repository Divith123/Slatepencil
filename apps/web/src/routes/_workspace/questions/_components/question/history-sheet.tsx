import type { QuestionDetailDto } from "@/lib/domain/questions";
import { Text } from "@repo/ui";

import { relativeTime } from "@/lib/time/dates";
import { EVENT_LABELS } from "../../_lib/format";

/** What happened to the question and who did it, newest first. Nothing here is ever changed or removed. */
export function HistorySheet({ question }: { question: QuestionDetailDto }) {
  return (
    <ol
      className={
        "slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_3 slatepencil-m_0 slatepencil-p_6 slatepencil-li-s_none slatepencil-ov-y_auto mdDown:slatepencil-p_4"
      }
    >
      {question.events.toReversed().map((event) => (
        <li
          key={event.id}
          className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_0.5"}
        >
          <Text weight="medium">
            {event.version > 0
              ? `${EVENT_LABELS[event.kind]}, version ${event.version}`
              : EVENT_LABELS[event.kind]}
          </Text>
          <Text color="secondary">{`${event.actorName} ${relativeTime(event.at)}`}</Text>
          {event.note ? <Text color="secondary">{event.note}</Text> : null}
        </li>
      ))}
    </ol>
  );
}
