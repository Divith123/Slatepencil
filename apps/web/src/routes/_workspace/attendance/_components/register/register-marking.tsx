import { useMemo } from "react";

import {
  Input,
  LightButton,
  OverflowingTextWithTooltip,
  SegmentedControl,
  Tag,
  Text,
} from "@repo/ui";

import {
  STATUSES,
  STATUS_COLORS,
  STATUS_LABELS,
  STATUS_LETTERS,
  type AttendanceStatus,
} from "../../_lib/types";
import { StatusTag } from "../status-tags";
import { fullName } from "@/routes/_components/data-grid/columns/person-name";

export interface MarkingEntry {
  status: AttendanceStatus | null;
  note: string;
}

const OPTIONS = STATUSES.map((status) => ({
  value: status,
  label: STATUS_LETTERS[status],
  "aria-label": STATUS_LABELS[status],
}));

/**
 * The students of a register and how each is marked, with the tally and the fill-everyone action.
 * Shared by the day's register and a lesson's register, which differ only in what is around them.
 */
export function RegisterMarking({
  students,
  draft,
  canEdit,
  onMark,
  onMarkAllPresent,
}: {
  students: readonly {
    id: string;
    firstName: string;
    lastName: string;
    admissionNumber: string | null;
  }[];
  /** What is marked so far, keyed by the student's id. */
  draft: ReadonlyMap<string, MarkingEntry>;
  canEdit: boolean;
  onMark: (studentId: string, patch: Partial<MarkingEntry>) => void;
  onMarkAllPresent: () => void;
}) {
  const tally = useMemo(() => {
    const counts: Record<AttendanceStatus | "unmarked", number> = {
      present: 0,
      absent: 0,
      late: 0,
      leave: 0,
      unmarked: 0,
    };
    for (const entry of draft.values()) counts[entry.status ?? "unmarked"] += 1;
    return counts;
  }, [draft]);

  return (
    <>
      <div
        className={
          "slatepencil-d_flex slatepencil-flex-wrap_wrap slatepencil-ai_center slatepencil-gap_1 slatepencil-px_3 slatepencil-pt_3"
        }
      >
        {STATUSES.map((status) =>
          tally[status] > 0 ? (
            <Tag key={status} color={STATUS_COLORS[status]} weight="medium">
              {`${tally[status]} ${STATUS_LABELS[status].toLowerCase()}`}
            </Tag>
          ) : null,
        )}
        {tally.unmarked > 0 ? (
          <Tag color="gray" weight="medium">
            {`${tally.unmarked} not marked`}
          </Tag>
        ) : null}
      </div>

      {canEdit ? (
        <div
          className={
            "slatepencil-d_flex slatepencil-ai_center slatepencil-jc_space-between slatepencil-gap_2 slatepencil-px_3 slatepencil-pt_2"
          }
        >
          <Text color="tertiary">P present · A absent · L late · Lv on leave</Text>
          {tally.unmarked > 0 ? (
            <LightButton onClick={onMarkAllPresent}>Mark the rest present</LightButton>
          ) : null}
        </div>
      ) : null}

      <ul
        className={
          "slatepencil-m_0 slatepencil-d_flex slatepencil-li-t_none slatepencil-flex-d_column slatepencil-p_0 slatepencil-py_2"
        }
      >
        {students.map((item) => {
          const entry = draft.get(item.id) ?? { status: null, note: "" };
          const name = fullName(item);
          const wantsNote = entry.status !== null && entry.status !== "present";
          return (
            <li
              key={item.id}
              className={
                "slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_1 slatepencil-px_3 slatepencil-py_1.5 [@media_(hover:_hover)]:[&:hover]:slatepencil-bg-c_background.transparent.lighter"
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
                    <OverflowingTextWithTooltip text={name} />
                  </Text>
                  {item.admissionNumber ? (
                    <Text color="tertiary">{item.admissionNumber}</Text>
                  ) : null}
                </div>
                {canEdit ? (
                  <SegmentedControl
                    aria-label={`Attendance of ${name}`}
                    value={entry.status ?? ""}
                    options={OPTIONS}
                    onValueChange={(next) => next !== "" && onMark(item.id, { status: next })}
                  />
                ) : entry.status ? (
                  <StatusTag status={entry.status} />
                ) : (
                  <Text color="tertiary">Not marked</Text>
                )}
              </div>
              {wantsNote && canEdit ? (
                <Input
                  size="sm"
                  autoComplete="off"
                  aria-label={`Note for ${name}`}
                  placeholder="Reason (optional)"
                  value={entry.note}
                  onValueChange={(note) => onMark(item.id, { note })}
                />
              ) : wantsNote && entry.note ? (
                <Text color="tertiary">{entry.note}</Text>
              ) : null}
            </li>
          );
        })}
      </ul>
    </>
  );
}
