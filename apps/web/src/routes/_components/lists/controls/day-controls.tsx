import { useState } from "react";

import {
  DatePickerCalendar,
  IconCalendar,
  IconChevronLeft,
  IconChevronRight,
  LightButton,
  LightIconButton,
  Popover,
} from "@repo/ui";

import { addDays } from "@/lib/time/dates";
import { useDateOrder } from "@/lib/time/date-format-context";
import { formatShortDate } from "@/lib/time/dates";

/**
 * Moves a view from day to day: back, forward, a calendar to jump with, and a way home to today.
 * Days after `latest` cannot be reached; it is today unless the view looks ahead, such as cover
 * arranged for next week. `null` lets every day be chosen.
 */
export function DayControls({
  date,
  today,
  latest = today,
  onChange,
}: {
  date: string;
  today: string;
  latest?: string | null;
  onChange: (next: string) => void;
}) {
  const dateOrder = useDateOrder();
  const [open, setOpen] = useState(false);

  return (
    <>
      <LightIconButton
        size="sm"
        aria-label="Previous day"
        onClick={() => onChange(addDays(date, -1))}
      >
        <IconChevronLeft />
      </LightIconButton>
      <Popover.Root open={open} onOpenChange={setOpen}>
        <Popover.Trigger
          render={
            <LightButton startIcon={<IconCalendar size="var(--t-icon-size-md)" />}>
              {formatShortDate(date, today)}
            </LightButton>
          }
        />
        <Popover.Popup side="bottom" align="end" sideOffset={8}>
          <DatePickerCalendar
            value={date}
            dateFormat={dateOrder}
            weekStartsOn={1}
            maxDate={latest ?? undefined}
            clear="none"
            onSelect={(next) => {
              setOpen(false);
              onChange(next);
            }}
          />
        </Popover.Popup>
      </Popover.Root>
      <LightIconButton
        size="sm"
        aria-label="Next day"
        disabled={latest !== null && date >= latest}
        onClick={() => onChange(addDays(date, 1))}
      >
        <IconChevronRight />
      </LightIconButton>
      {date !== today ? <LightButton onClick={() => onChange(today)}>Today</LightButton> : null}
    </>
  );
}
