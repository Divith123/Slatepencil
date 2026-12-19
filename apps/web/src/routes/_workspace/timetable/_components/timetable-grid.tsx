import { cx } from "@repo/ui/class-names";
import type { KeyboardEvent } from "react";

import { IconCalendar, IconClock, OverflowingTextWithTooltip, RecordTable, Text } from "@repo/ui";

import { DAY_LABELS, DAY_SHORT, cellKey, timeRange, type DayId, type Period } from "../_lib/types";
import { useTerms } from "@/lib/institution/terms-context";

/** What the grid needs to know of a slot of the day: when it is, and whether it is a break. */
export type GridPeriod = Pick<Period, "id" | "name" | "startTime" | "endTime" | "isBreak">;

/** What one cell of the week shows: the main line, and a quieter one under it. */
export interface GridCellContent {
  primary: string;
  secondary?: string;
}

const ACTIVE_CELL = "slatepencil-bg-c_background.transparent.light";
const EDITABLE_CELL =
  "slatepencil-cursor_pointer [@media_(hover:_hover)]:[&:hover]:slatepencil-bg-c_background.transparent.lighter [&:focus-visible]:slatepencil-ring_{borderWidths.focused}_solid_{colors.accent.accent9} [&:focus-visible]:slatepencil-ring-o_-2px";

/** Runs the action when Enter or Space is pressed on a cell, as a button would. */
function pressed(event: KeyboardEvent, action: () => void) {
  if (event.key !== "Enter" && event.key !== " ") return;
  event.preventDefault();
  action();
}

/**
 * A week laid out as a table: a row for each slot of the day, a column for each day lessons are
 * held. Pass `onSelect` to make the cells pressable, for a grid that can be edited.
 */
export function TimetableGrid({
  label,
  days,
  periods,
  cellAt,
  activeKey = null,
  onSelect,
}: {
  label: string;
  days: readonly DayId[];
  periods: readonly GridPeriod[];
  cellAt: (day: DayId, period: GridPeriod) => GridCellContent | null;
  /** The cell whose lesson is open beside the grid. */
  activeKey?: string | null;
  onSelect?: (day: DayId, period: GridPeriod) => void;
}) {
  const terms = useTerms();
  const columns = `minmax(150px, 170px) repeat(${days.length}, minmax(130px, 1fr))`;

  return (
    <RecordTable.Root
      aria-label={label}
      columns={columns}
      selectable={false}
      className={"slatepencil---tw-record-row-height_{spacing.12}"}
    >
      <RecordTable.HeaderRow>
        <RecordTable.HeaderCell pinned icon={<IconClock />}>
          {terms.period.one}
        </RecordTable.HeaderCell>
        {days.map((day) => (
          <RecordTable.HeaderCell key={day} icon={<IconCalendar />}>
            {DAY_SHORT[day]}
          </RecordTable.HeaderCell>
        ))}
      </RecordTable.HeaderRow>

      {periods.map((period) => (
        <RecordTable.Row key={period.id}>
          <RecordTable.Cell pinned tone={period.isBreak ? "tertiary" : "primary"}>
            <div
              className={
                "slatepencil-d_flex slatepencil-min-w_0px slatepencil-flex-d_column slatepencil-jc_center"
              }
            >
              <Text
                render={<span className={"slatepencil-min-w_0px"} />}
                weight="medium"
                color={period.isBreak ? "tertiary" : "primary"}
              >
                <OverflowingTextWithTooltip text={period.name} />
              </Text>
              <Text color="tertiary">{timeRange(period)}</Text>
            </div>
          </RecordTable.Cell>
          {days.map((day) => {
            const content = period.isBreak ? null : cellAt(day, period);
            const key = cellKey(day, period.id);
            const where = `${DAY_LABELS[day]}, ${period.name}`;
            const editable = onSelect !== undefined && !period.isBreak;
            return (
              <RecordTable.Cell
                key={day}
                {...(editable
                  ? {
                      tabIndex: 0,
                      "aria-label": content
                        ? `${where}: ${content.primary}${content.secondary ? `, ${content.secondary}` : ""}`
                        : `${where}: empty`,
                      onClick: () => onSelect(day, period),
                      onKeyDown: (event: KeyboardEvent) =>
                        pressed(event, () => onSelect(day, period)),
                    }
                  : {})}
                className={
                  editable ? cx(EDITABLE_CELL, activeKey === key ? ACTIVE_CELL : "") : undefined
                }
              >
                {content ? (
                  <div
                    className={
                      "slatepencil-d_flex slatepencil-min-w_0px slatepencil-flex-d_column slatepencil-jc_center"
                    }
                  >
                    <Text render={<span className={"slatepencil-min-w_0px"} />} weight="medium">
                      <OverflowingTextWithTooltip text={content.primary} />
                    </Text>
                    {content.secondary ? (
                      <Text render={<span className={"slatepencil-min-w_0px"} />} color="tertiary">
                        <OverflowingTextWithTooltip text={content.secondary} />
                      </Text>
                    ) : null}
                  </div>
                ) : null}
              </RecordTable.Cell>
            );
          })}
        </RecordTable.Row>
      ))}
    </RecordTable.Root>
  );
}
