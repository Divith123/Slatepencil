import { cx } from "@repo/ui/class-names";
import { useRef, type KeyboardEvent } from "react";
import { compareItems, coversDay, isDayOff, type CalendarItemDto } from "@/lib/domain/calendar";
import { Text } from "@repo/ui";

import { addDays } from "@/lib/time/dates";
import { longDay, monthTitle, weekdayName } from "../_lib/dates";
import { lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";
import { closedLabel, colorOf } from "../_lib/presentation";

/** How many items a day shows before it folds the rest into "+N more". */
const SHOWN = 3;

/** Arrow keys move a day or a week; Home and End go to the start or end of the week. */
const MOVES: Record<string, (day: string, weekStart: string) => string> = {
  ArrowLeft: (day) => addDays(day, -1),
  ArrowRight: (day) => addDays(day, 1),
  ArrowUp: (day) => addDays(day, -7),
  ArrowDown: (day) => addDays(day, 7),
  Home: (_, weekStart) => weekStart,
  End: (_, weekStart) => addDays(weekStart, 6),
};

const dayButton =
  "slatepencil-d_flex slatepencil-w_100% slatepencil-h_100% slatepencil-min-h_116px slatepencil-min-w_0px slatepencil-flex-d_column slatepencil-gap_1 slatepencil-p_1.5 slatepencil-ta_start slatepencil-bg-c_transparent slatepencil-cursor_pointer slatepencil-trs_background_{durations.xxshort}_{easings.outPractical} [@media_(hover:_hover)]:[&:hover]:slatepencil-bg-c_background.transparent.lighter [&:focus-visible]:slatepencil-ring_{borderWidths.focused}_solid_{colors.accent.accent9} [&:focus-visible]:slatepencil-ring-o_-2px";
const dayCell =
  "slatepencil-w_calc(100%_/_7) slatepencil-p_0 slatepencil-va_top slatepencil-bd-r-w_default slatepencil-bd-b-w_default slatepencil-bd-c_border.color.light slatepencil-bg-c_background.primary";
const outside = "slatepencil-bg-c_background.secondary";
const closedDay = "slatepencil-bg-c_color-mix(in_srgb,_{colors.red3}_55%,_transparent)";
const dayNumber =
  "slatepencil-d_inline-flex slatepencil-w_24px slatepencil-h_24px slatepencil-flex-sh_0 slatepencil-ai_center slatepencil-jc_center slatepencil-bdr_pill";
/* The brand fill under inverse text, as on a solid button. */
const todayNumber = "slatepencil-bg-c_accent.solid slatepencil-c_font.color.inverted";
const bar =
  "slatepencil-d_flex slatepencil-min-w_0px slatepencil-ai_center slatepencil-gap_1 slatepencil-px_1.5 slatepencil-py_0.5 slatepencil-bdr_sm slatepencil-bd-s-w_3px slatepencil-border-inline-start-style_solid slatepencil-ov_hidden slatepencil-white-space_nowrap";

/** One item inside a day, as a bar in its layer's colour. */
function ItemBar({ item }: { item: CalendarItemDto }) {
  const color = colorOf(item);
  return (
    <span
      className={bar}
      style={{
        backgroundColor: `var(--t-color-${color}3)`,
        borderInlineStartColor: `var(--t-color-${color}9)`,
        color: `var(--t-color-${color}11)`,
      }}
    >
      <Text size="sm" overflow="ellipsis" render={<span />}>
        {item.startTime ? `${item.startTime} ${item.title}` : item.title}
      </Text>
    </span>
  );
}

/**
 * Six weeks, Monday first. Each day lists what falls on it (days off first) and opens in the side
 * panel; days outside the month are dimmed and closed days are tinted. It is a table, Monday first,
 * with one tab stop: the arrow keys move between days, and each day is named in full.
 */
export function MonthGrid({
  days,
  month,
  today,
  focusDay,
  items,
  onFocusDay,
  onOpenDay,
}: {
  days: readonly string[];
  /** `YYYY-MM` of the month shown, so the days around it can be dimmed. */
  month: string;
  today: string;
  /** The day the keyboard is on; the grid's only tab stop. */
  focusDay: string;
  items: readonly CalendarItemDto[];
  onFocusDay: (day: string) => void;
  onOpenDay: (day: string) => void;
}) {
  const terms = useTerms();
  const grid = useRef<HTMLTableElement>(null);
  const weeks = Array.from({ length: days.length / 7 }, (_, index) =>
    days.slice(index * 7, index * 7 + 7),
  );

  function move(event: KeyboardEvent<HTMLButtonElement>, day: string, weekStart: string) {
    const next = MOVES[event.key]?.(day, weekStart);
    if (!next) return;
    event.preventDefault();
    onFocusDay(next);
    // A day in the grid takes focus at once; one beyond it does after the month turns.
    requestAnimationFrame(() =>
      grid.current?.querySelector<HTMLButtonElement>(`[data-day="${next}"]`)?.focus(),
    );
  }

  return (
    <table
      ref={grid}
      aria-label={monthTitle(`${month}-01`)}
      className={
        "slatepencil-w_100% slatepencil-tbl_fixed slatepencil-bd-cl_separate slatepencil-bd-sp_0 slatepencil-bd-t-w_default slatepencil-bd-l-w_default slatepencil-bd-c_border.color.light slatepencil-bdr_md slatepencil-ov_hidden"
      }
    >
      <thead>
        <tr>
          {weeks[0]?.map((day) => (
            <th
              key={day}
              scope="col"
              className={
                "slatepencil-px_2 slatepencil-py_1.5 slatepencil-ta_start slatepencil-bd-r-w_default slatepencil-bd-b-w_default slatepencil-bd-c_border.color.light slatepencil-bg-c_background.secondary"
              }
            >
              <Text size="sm" weight="medium" color="tertiary" render={<span />}>
                {weekdayName(day)}
              </Text>
            </th>
          ))}
        </tr>
      </thead>
      <tbody>
        {weeks.map((week) => (
          <tr key={week[0]}>
            {week.map((day) => {
              const onDay = items.filter((item) => coversDay(item, day)).toSorted(compareItems);
              const closed = onDay.some((item) => item.layer === "school" && isDayOff(item.type));
              const isToday = day === today;
              const inMonth = day.startsWith(month);
              const count = onDay.length === 1 ? "1 item" : `${onDay.length} items`;
              return (
                <td key={day} className={cx(dayCell, !inMonth && outside, closed && closedDay)}>
                  <button
                    type="button"
                    data-day={day}
                    tabIndex={day === focusDay ? 0 : -1}
                    aria-label={`${longDay(day)}${isToday ? ", today" : ""}${closed ? `, ${lower(closedLabel(terms))}` : ""}${onDay.length > 0 ? `, ${count}` : ""}`}
                    aria-current={isToday ? "date" : undefined}
                    className={dayButton}
                    onClick={() => onOpenDay(day)}
                    onFocus={() => day !== focusDay && onFocusDay(day)}
                    onKeyDown={(event) => move(event, day, week[0] as string)}
                  >
                    <span className={cx(dayNumber, isToday && todayNumber)} aria-hidden>
                      <Text
                        size="sm"
                        weight={isToday ? "medium" : "regular"}
                        color={isToday ? undefined : inMonth ? "primary" : "light"}
                        render={<span />}
                      >
                        {Number(day.slice(8))}
                      </Text>
                    </span>
                    <span
                      aria-hidden
                      className={
                        "slatepencil-d_flex slatepencil-min-w_0px slatepencil-flex-d_column slatepencil-gap_0.5"
                      }
                    >
                      {onDay.slice(0, SHOWN).map((item) => (
                        <ItemBar key={item.key} item={item} />
                      ))}
                      {onDay.length > SHOWN ? (
                        <Text size="sm" color="tertiary" render={<span />}>
                          +{onDay.length - SHOWN} more
                        </Text>
                      ) : null}
                    </span>
                  </button>
                </td>
              );
            })}
          </tr>
        ))}
      </tbody>
    </table>
  );
}
