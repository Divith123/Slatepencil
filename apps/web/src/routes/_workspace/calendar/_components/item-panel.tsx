import { Link } from "@/lib/nav";
import { compareItems, coversDay, isDayOff, type CalendarItemDto } from "@/lib/domain/calendar";
import {
  Button,
  Heading,
  IconArrowUpRight,
  IconCalendar,
  IconClock,
  IconPin,
  IconPlus,
  IconUsers,
  PropertyList,
  SidePanel,
  Tag,
  Text,
} from "@repo/ui";

import { RecordPanelTopBar } from "@/routes/_components/records/layout/record-panel-top-bar";
import { longDay } from "../_lib/dates";
import { useTerms } from "@/lib/institution/terms-context";
import {
  AUDIENCE_LABELS,
  closedLabel,
  colorOf,
  layerLabel,
  timeLabel,
  typeLabels,
} from "../_lib/presentation";
import { spanLabel } from "@/lib/time/dates";

/** One item, read-only. A school entry is edited in its own panel; another module's item links to its page. */
export function ItemPanel({ item, onClose }: { item: CalendarItemDto; onClose: () => void }) {
  const terms = useTerms();
  return (
    <>
      <RecordPanelTopBar
        chip={
          <Tag color={colorOf(item)} weight="medium" overflow="keep">
            {item.layer === "school" ? typeLabels(terms)[item.type] : layerLabel(item.layer, terms)}
          </Tag>
        }
        onClose={onClose}
      />
      <SidePanel.Body>
        <div className={"slatepencil-px_3 slatepencil-pt_3"}>
          <Heading level={2} size="lg">
            {item.title}
          </Heading>
        </div>
        <PropertyList.Root>
          <PropertyList.Property icon={<IconCalendar />} label="When">
            {spanLabel(item.startDate, item.endDate)}
          </PropertyList.Property>
          <PropertyList.Property icon={<IconClock />} label="Time">
            {timeLabel(item)}
          </PropertyList.Property>
          <PropertyList.Property icon={<IconPin />} label="Place" placeholder="Not set">
            {item.location}
          </PropertyList.Property>
          <PropertyList.Property icon={<IconUsers />} label="For">
            {AUDIENCE_LABELS[item.audience]}
          </PropertyList.Property>
        </PropertyList.Root>
        {item.description || item.detail ? (
          <div
            className={
              "slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_1 slatepencil-p_3"
            }
          >
            {item.description ? <Text>{item.description}</Text> : null}
            {item.detail ? <Text color="tertiary">{item.detail}</Text> : null}
          </div>
        ) : null}
      </SidePanel.Body>
      {item.href ? (
        <SidePanel.Footer>
          <Button
            render={<Link href={item.href} />}
            startIcon={<IconArrowUpRight size="var(--t-icon-size-md)" />}
          >
            Open in {layerLabel(item.layer, terms)}
          </Button>
        </SidePanel.Footer>
      ) : null}
    </>
  );
}

/** Everything on one day, days off first, with a way to add an entry to it. */
export function DayPanel({
  day,
  today,
  items,
  canAdd,
  onOpenItem,
  onAdd,
  onClose,
}: {
  day: string;
  today: string;
  items: readonly CalendarItemDto[];
  canAdd: boolean;
  onOpenItem: (item: CalendarItemDto) => void;
  onAdd: () => void;
  onClose: () => void;
}) {
  const terms = useTerms();
  const onDay = items.filter((item) => coversDay(item, day)).toSorted(compareItems);
  const closed = onDay.some((item) => item.layer === "school" && isDayOff(item.type));

  return (
    <>
      <RecordPanelTopBar
        chip={
          <Text weight="medium">
            {day === today ? "Today" : closed ? closedLabel(terms) : "Day"}
          </Text>
        }
        onClose={onClose}
      />
      <SidePanel.Body>
        <div className={"slatepencil-px_3 slatepencil-pt_3 slatepencil-pb_2"}>
          <Heading level={2} size="lg">
            {longDay(day)}
          </Heading>
        </div>
        {onDay.length === 0 ? (
          <div className={"slatepencil-px_3"}>
            <Text color="tertiary">Nothing on the calendar this day.</Text>
          </div>
        ) : (
          <ul
            className={
              "slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_0.5 slatepencil-px_2"
            }
          >
            {onDay.map((item) => (
              <li key={item.key}>
                <button
                  type="button"
                  onClick={() => onOpenItem(item)}
                  className={
                    "slatepencil-d_flex slatepencil-w_100% slatepencil-ai_center slatepencil-gap_2 slatepencil-px_2 slatepencil-py_2 slatepencil-bdr_md slatepencil-ta_start slatepencil-cursor_pointer [@media_(hover:_hover)]:[&:hover]:slatepencil-bg-c_background.transparent.lighter [&:focus-visible]:slatepencil-ring_{borderWidths.focused}_solid_{colors.accent.accent9}"
                  }
                >
                  <span
                    aria-hidden
                    className={"slatepencil-w_4px slatepencil-as_stretch slatepencil-bdr_pill"}
                    style={{ backgroundColor: `var(--t-color-${colorOf(item)}9)` }}
                  />
                  <span
                    className={
                      "slatepencil-d_flex slatepencil-min-w_0px slatepencil-flex_1 slatepencil-flex-d_column"
                    }
                  >
                    <Text weight="medium" overflow="ellipsis" render={<span />}>
                      {item.title}
                    </Text>
                    <Text color="tertiary" overflow="ellipsis" render={<span />}>
                      {[timeLabel(item), item.location || item.detail].filter(Boolean).join(" · ")}
                    </Text>
                  </span>
                  <Tag color={colorOf(item)} overflow="keep">
                    {layerLabel(item.layer, terms)}
                  </Tag>
                </button>
              </li>
            ))}
          </ul>
        )}
      </SidePanel.Body>
      {canAdd ? (
        <SidePanel.Footer>
          <Button
            variant="solid"
            color="accent"
            startIcon={<IconPlus size="var(--t-icon-size-md)" />}
            onClick={onAdd}
          >
            Add to this day
          </Button>
        </SidePanel.Footer>
      ) : null}
    </>
  );
}
