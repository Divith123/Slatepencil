import { compareItems, coversDay, type CalendarItemDto } from "@/lib/domain/calendar";
import { Heading, Tag, Text } from "@repo/ui";

import { longDay } from "../_lib/dates";
import { useTerms } from "@/lib/institution/terms-context";
import { colorOf, layerLabel, timeLabel } from "../_lib/presentation";

const itemRow =
  "slatepencil-d_grid slatepencil-grid-tc_112px_minmax(0,_1fr)_auto slatepencil-ai_center slatepencil-gap_3 slatepencil-w_100% slatepencil-px_3 slatepencil-py_2 slatepencil-bdr_md slatepencil-ta_start slatepencil-bg-c_transparent slatepencil-cursor_pointer [@media_(hover:_hover)]:[&:hover]:slatepencil-bg-c_background.transparent.lighter [&:focus-visible]:slatepencil-ring_{borderWidths.focused}_solid_{colors.accent.accent9} [&:focus-visible]:slatepencil-ring-o_1px mdDown:slatepencil-grid-tc_minmax(0,_1fr)_auto";

/**
 * The same items as a list, one heading per day that has something: easier to scan for the
 * week ahead, on a phone and with a screen reader. Each item opens in the side panel.
 */
export function AgendaList({
  days,
  today,
  items,
  onOpenItem,
}: {
  days: readonly string[];
  today: string;
  items: readonly CalendarItemDto[];
  onOpenItem: (item: CalendarItemDto) => void;
}) {
  const terms = useTerms();
  const filled = days
    .map((day) => ({
      day,
      items: items.filter((item) => coversDay(item, day)).toSorted(compareItems),
    }))
    .filter((entry) => entry.items.length > 0);

  if (filled.length === 0) {
    return (
      <div className={"slatepencil-py_10 slatepencil-ta_center"}>
        <Text color="tertiary">Nothing on the calendar for these days.</Text>
      </div>
    );
  }

  return (
    <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_4"}>
      {filled.map(({ day, items: onDay }) => (
        <section key={day} aria-labelledby={`agenda-${day}`}>
          <div
            className={
              "slatepencil-d_flex slatepencil-ai_baseline slatepencil-gap_2 slatepencil-px_3 slatepencil-pb_1"
            }
          >
            <Heading level={3} size="sm" id={`agenda-${day}`}>
              {longDay(day)}
            </Heading>
            {day === today ? (
              <Tag color="purple" weight="medium" overflow="keep">
                Today
              </Tag>
            ) : null}
          </div>
          <ul className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_0.5"}>
            {onDay.map((item) => (
              <li key={item.key}>
                <button type="button" className={itemRow} onClick={() => onOpenItem(item)}>
                  <Text color="tertiary" render={<span />} className={"mdDown:slatepencil-d_none"}>
                    {timeLabel(item)}
                  </Text>
                  <span
                    className={"slatepencil-d_flex slatepencil-min-w_0px slatepencil-flex-d_column"}
                  >
                    <Text weight="medium" overflow="ellipsis" render={<span />}>
                      {item.title}
                    </Text>
                    {item.detail || item.location ? (
                      <Text color="tertiary" overflow="ellipsis" render={<span />}>
                        {[item.location, item.detail].filter(Boolean).join(" · ")}
                      </Text>
                    ) : null}
                  </span>
                  <Tag color={colorOf(item)} weight="medium" overflow="keep">
                    {layerLabel(item.layer, terms)}
                  </Tag>
                </button>
              </li>
            ))}
          </ul>
        </section>
      ))}
    </div>
  );
}
