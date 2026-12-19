import type { AwardDto } from "@/lib/domain/scholarships";
import { Text } from "@repo/ui";

import { relativeTime } from "@/lib/time/dates";

interface Step {
  key: string;
  what: string;
  by: string;
  at: string;
  note: string;
}

/** What happened to the application, in the order it happened. */
function stepsOf(award: AwardDto): Step[] {
  const steps: Step[] = [
    {
      key: "raised",
      what: "Applied",
      by: award.raisedByName,
      at: award.raisedAt,
      note: award.statement,
    },
  ];
  if (award.decidedAt) {
    const approved = award.status === "approved" || award.status === "revoked";
    steps.push({
      key: "decided",
      what: approved ? "Approved" : "Declined",
      by: award.decidedByName,
      at: award.decidedAt,
      note: award.decisionNote,
    });
  }
  if (award.revokedAt) {
    steps.push({
      key: "revoked",
      what: "Taken back",
      by: award.revokedByName,
      at: award.revokedAt,
      note: award.revokeReason,
    });
  }
  return steps;
}

export function AwardHistorySheet({ award }: { award: AwardDto }) {
  return (
    <ol
      className={
        "slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_4 slatepencil-m_0 slatepencil-p_6 slatepencil-li-s_none slatepencil-ov-y_auto mdDown:slatepencil-p_4"
      }
    >
      {stepsOf(award).map((step) => (
        <li
          key={step.key}
          className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_0.5"}
        >
          <Text weight="medium">{step.what}</Text>
          <Text color="secondary">{`${step.by} ${relativeTime(step.at)}`}</Text>
          {step.note ? (
            <Text color="secondary" className={"slatepencil-white-space_pre-wrap"}>
              {step.note}
            </Text>
          ) : null}
        </li>
      ))}
    </ol>
  );
}
