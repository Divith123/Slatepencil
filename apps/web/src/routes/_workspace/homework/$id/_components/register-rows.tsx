import {
  DatePicker,
  Input,
  OverflowingTextWithTooltip,
  SegmentedControl,
  Tag,
  Text,
} from "@repo/ui";

import type { HomeworkDetail, HomeworkRow, HomeworkState } from "../../_lib/types";
import { useDateOrder, useDatePlaceholder, useFormatDate } from "@/lib/time/date-format-context";
import { STATE_LABELS, STATE_COLORS, type Draft, draftOf, STATE_OPTIONS } from "./register-state";

/**
 * Everyone the assignment reaches, one line each: what the work is now, and — for whoever may
 * evaluate — the fields its state calls for. The draft, not the server, holds what is on show
 * until the person saves.
 */
export function RegisterRows({
  homework,
  draft,
  onMark,
}: {
  homework: HomeworkDetail;
  draft: Map<string, Draft>;
  onMark: (studentId: string, patch: Partial<Draft>) => void;
}) {
  if (homework.rows.length === 0) {
    return (
      <div className={"slatepencil-px_6 slatepencil-pt_4"}>
        <Text color="tertiary">There are no learners in this group yet.</Text>
      </div>
    );
  }

  return (
    <ul
      className={
        "slatepencil-m_0 slatepencil-d_flex slatepencil-li-t_none slatepencil-flex-d_column slatepencil-p_0 slatepencil-py_2"
      }
    >
      {homework.rows.map((row) => (
        <RegisterRow
          key={row.studentId}
          homework={homework}
          row={row}
          now={draft.get(row.studentId) ?? draftOf(row)}
          onMark={onMark}
        />
      ))}
    </ul>
  );
}

function RegisterRow({
  homework,
  row,
  now,
  onMark,
}: {
  homework: HomeworkDetail;
  row: HomeworkRow;
  now: Draft;
  onMark: (studentId: string, patch: Partial<Draft>) => void;
}) {
  const late = now.handedOn !== null && now.handedOn > homework.dueOn;
  const missing = now.state === "assigned" && homework.dueOn < homework.today && row.turn === 0;
  const formatDate = useFormatDate();

  return (
    <li
      className={
        "slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_1 slatepencil-px_6 slatepencil-py_1.5 [@media_(hover:_hover)]:[&:hover]:slatepencil-bg-c_background.transparent.lighter"
      }
    >
      <div
        className={
          "slatepencil-d_flex slatepencil-ai_center slatepencil-jc_space-between slatepencil-gap_2"
        }
      >
        <div
          className={
            "slatepencil-d_flex slatepencil-min-w_0px slatepencil-flex_1 slatepencil-flex-d_column"
          }
        >
          <Text render={<span className={"slatepencil-min-w_0px"} />} weight="medium">
            <OverflowingTextWithTooltip text={row.name} />
          </Text>
          <div className={"slatepencil-d_flex slatepencil-gap_1 slatepencil-ai_center"}>
            {row.admissionNumber ? <Text color="tertiary">{row.admissionNumber}</Text> : null}
            {row.sectionName ? <Text color="tertiary">{row.sectionName}</Text> : null}
            {late ? (
              <Tag color="amber" weight="medium">
                Late
              </Tag>
            ) : null}
            {missing ? (
              <Tag color="red" weight="medium">
                Missing
              </Tag>
            ) : null}
            {row.turn > 1 ? (
              <Tag color="sky" weight="medium">
                {`${row.turn}nd hand-in`}
              </Tag>
            ) : null}
          </div>
        </div>
        {homework.can.evaluate ? (
          <SegmentedControl
            aria-label={`Work of ${row.name}`}
            value={now.state}
            options={STATE_OPTIONS}
            onValueChange={(next) => onMark(row.studentId, { state: next })}
          />
        ) : (
          <Tag color={STATE_COLORS[row.state]} weight="medium">
            {STATE_LABELS[row.state]}
          </Tag>
        )}
      </div>
      {homework.can.evaluate && now.state !== "assigned" ? (
        <StateFields row={row} now={now} onMark={onMark} />
      ) : null}
      {row.state === "returned" && row.returnedByName ? (
        <Text color="tertiary">
          {`Returned by ${row.returnedByName}${row.returnedAt ? ` on ${formatDate(row.returnedAt.slice(0, 10))}` : ""}`}
        </Text>
      ) : null}
    </li>
  );
}

/** The fields one state calls for: the hand-in day, the learner's note, feedback or a reason. */
function StateFields({
  row,
  now,
  onMark,
}: {
  row: HomeworkRow;
  now: Draft;
  onMark: (studentId: string, patch: Partial<Draft>) => void;
}) {
  const dateOrder = useDateOrder();
  const datePlaceholder = useDatePlaceholder();
  return (
    <div
      className={
        "slatepencil-d_flex slatepencil-flex-wrap_wrap slatepencil-ai_center slatepencil-gap_2"
      }
    >
      {now.state !== "excused" ? (
        <DatePicker
          size="sm"
          dateFormat={dateOrder}
          aria-label={`Handed in on, for ${row.name}`}
          placeholder={`Handed in (${datePlaceholder})`}
          value={now.handedOn}
          onChange={(handedOn) => onMark(row.studentId, { handedOn })}
        />
      ) : null}
      {now.state === "submitted" ? (
        <Input
          size="sm"
          autoComplete="off"
          aria-label={`Note from ${row.name}`}
          placeholder="Note from the learner (optional)"
          value={now.note}
          onValueChange={(note) => onMark(row.studentId, { note })}
        />
      ) : null}
      {now.state === "returned" ? (
        <Input
          size="sm"
          autoComplete="off"
          aria-label={`Feedback for ${row.name}`}
          placeholder="Feedback for the learner"
          value={now.feedback}
          onValueChange={(feedback) => onMark(row.studentId, { feedback })}
        />
      ) : null}
      {now.state === "excused" ? (
        <Input
          size="sm"
          autoComplete="off"
          aria-label={`Reason for excusing ${row.name}`}
          placeholder="Reason the work is excused"
          value={now.note}
          onValueChange={(note) => onMark(row.studentId, { note })}
        />
      ) : null}
    </div>
  );
}

export const stateTally = (
  rows: readonly HomeworkRow[],
  state: HomeworkState,
  draft: Map<string, Draft>,
): number => rows.filter((row) => (draft.get(row.studentId)?.state ?? row.state) === state).length;
