import { Checkbox, DatePicker, Field, Text, TimePicker } from "@repo/ui";

import { WEEK, daysOfMask, maskOfDays, type TimeWindow } from "@/lib/domain/calendar";

import { useDateOrder } from "@/lib/time/date-format-context";

export const NO_LIMITS: TimeWindow = {
  validFrom: null,
  validUntil: null,
  weekdays: null,
  fromTime: null,
  untilTime: null,
};

const DAY_OPTIONS = WEEK.map((day) => ({ value: String(day.bit), label: day.short }));

/**
 * When something holds: a permission to collect a child, a card's way into a door. Everything left
 * empty is no limit, so with nothing set it holds at all times; each thing set narrows it. The
 * editor says so, since "nothing chosen" reads as "never" to many people.
 */
export function WindowEditor({
  value,
  onChange,
  emptyMeans = "the permission then holds at all times",
}: {
  value: TimeWindow;
  onChange: (next: TimeWindow) => void;
  /** What no limit comes to, finishing "Leave these empty for no limit: ...". */
  emptyMeans?: string;
}) {
  const dateOrder = useDateOrder();
  const set = (patch: Partial<TimeWindow>) => onChange({ ...value, ...patch });
  const chosen = value.weekdays === null ? [] : daysOfMask(value.weekdays).map(String);

  return (
    <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_3"}>
      <Text color="tertiary">{`Leave these empty for no limit: ${emptyMeans}.`}</Text>
      <Field.Root>
        <Field.Label>Only on these days of the week</Field.Label>
        <Checkbox.Group
          aria-label="Days of the week"
          options={DAY_OPTIONS}
          value={chosen}
          onValueChange={(days) => set({ weekdays: maskOfDays(days.map(Number)) })}
        />
      </Field.Root>
      <div className={"slatepencil-d_grid slatepencil-grid-tc_1fr_1fr slatepencil-gap_3"}>
        <Field.Root>
          <Field.Label>From (time)</Field.Label>
          <TimePicker
            aria-label="Allowed from"
            value={value.fromTime}
            onChange={(next) => set({ fromTime: next })}
          />
        </Field.Root>
        <Field.Root>
          <Field.Label>Until (time)</Field.Label>
          <TimePicker
            aria-label="Allowed until"
            value={value.untilTime}
            invalid={
              value.fromTime !== null &&
              value.untilTime !== null &&
              value.untilTime <= value.fromTime
            }
            onChange={(next) => set({ untilTime: next })}
          />
        </Field.Root>
        <Field.Root>
          <Field.Label>First day</Field.Label>
          <DatePicker
            aria-label="First day"
            value={value.validFrom}
            dateFormat={dateOrder}
            maxDate={value.validUntil ?? undefined}
            onChange={(next) => set({ validFrom: next })}
          />
        </Field.Root>
        <Field.Root>
          <Field.Label>Last day</Field.Label>
          <DatePicker
            aria-label="Last day"
            value={value.validUntil}
            dateFormat={dateOrder}
            minDate={value.validFrom ?? undefined}
            onChange={(next) => set({ validUntil: next })}
          />
        </Field.Root>
      </div>
    </div>
  );
}
