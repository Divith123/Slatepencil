import { DetailSection, OverflowingTextWithTooltip, Text } from "@repo/ui";

import { STATUS_LABELS, type RegisterChange } from "../../_lib/types";
import { StatusTag } from "../status-tags";
import { formatStamp } from "@/lib/time/dates";

/** How a change reads: what the mark was, what it became; a mark taken back reads "Not marked". */
const said = (status: RegisterChange["priorStatus"]): string =>
  status === null ? "Not marked" : STATUS_LABELS[status];

/**
 * The recorded changes to marks: what each was, what it became, who changed it and why, newest
 * first. Shown under a register, a lesson's register and a person's history alike.
 */
export function CorrectionsList({
  changes,
  total,
  formatDate,
}: {
  changes: readonly RegisterChange[];
  /** How many changes there are in all, which can be more than the ones kept here. */
  total: number;
  formatDate: (iso: string) => string;
}) {
  return (
    <DetailSection title="Changes" count={total}>
      {changes.map((change) => (
        <div
          key={`${change.studentId}-${change.at}`}
          className={
            "slatepencil-d_flex slatepencil-ai_flex-start slatepencil-jc_space-between slatepencil-gap_2 slatepencil-px_3 slatepencil-py_1"
          }
        >
          <div
            className={
              "slatepencil-d_flex slatepencil-min-w_0px slatepencil-flex_1 slatepencil-flex-d_column slatepencil-gap_0.5"
            }
          >
            {change.studentName ? (
              <Text weight="medium" render={<span className={"slatepencil-min-w_0px"} />}>
                <OverflowingTextWithTooltip text={change.studentName} />
              </Text>
            ) : null}
            <Text color="tertiary">{`${said(change.priorStatus)} → ${said(change.newStatus)}`}</Text>
            {change.reason ? (
              <Text color="tertiary" render={<div className={"slatepencil-min-w_0px"} />}>
                {`“${change.reason}”`}
              </Text>
            ) : null}
            <Text color="tertiary">
              {`${change.actorName} · ${formatDate(change.at)} at ${formatStamp(change.at)}`}
            </Text>
          </div>
          {change.newStatus === null ? (
            <Text color="tertiary">Taken back</Text>
          ) : (
            <StatusTag status={change.newStatus} />
          )}
        </div>
      ))}
      {changes.length === 0 ? (
        <div className={"slatepencil-px_3"}>
          <Text color="tertiary">No mark was changed after the register was first taken</Text>
        </div>
      ) : null}
      {total > changes.length ? (
        <div className={"slatepencil-px_3 slatepencil-pt_1"}>
          <Text color="tertiary">{`Showing the latest ${changes.length} of ${total}.`}</Text>
        </div>
      ) : null}
    </DetailSection>
  );
}
