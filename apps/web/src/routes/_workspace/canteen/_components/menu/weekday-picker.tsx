import { Checkbox, Text } from "@repo/ui";

import { WEEK, daysOfMask, maskOfDays } from "@/lib/domain/calendar";

const DAY_OPTIONS = WEEK.map((day) => ({ value: String(day.bit), label: day.short }));

/**
 * The days of the week something is on. Nothing ticked is every day, and the picker says so, since
 * an empty row of boxes reads as "never" to many people.
 */
export function WeekdayPicker({
  label,
  value,
  onChange,
}: {
  label: string;
  value: number | null;
  onChange: (next: number | null) => void;
}) {
  const chosen = value === null ? [] : daysOfMask(value).map(String);
  return (
    <>
      <Checkbox.Group
        aria-label={label}
        options={DAY_OPTIONS}
        value={chosen}
        onValueChange={(days) => onChange(maskOfDays(days.map(Number)))}
      />
      <Text color="tertiary">Leave them all empty for every day.</Text>
    </>
  );
}
