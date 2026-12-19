import { TimePicker, Form } from "@repo/ui";

import { OptionSelect } from "@/routes/_components/forms/fields/option-select";

export const KIND_OPTIONS = [
  { value: "lesson", label: "Lesson" },
  { value: "break", label: "Break" },
] as const;

export const kindOf = (isBreak: boolean): "lesson" | "break" => (isBreak ? "break" : "lesson");

/** A typed time of day in a form. */
export function TimeField({
  label,
  value,
  onChange,
}: {
  label: string;
  value: string | null;
  onChange: (next: string | null) => void;
}) {
  return (
    <Form.Item field={`period-${label.toLowerCase()}`} label={label}>
      <TimePicker aria-label={label} placeholder="HH:MM" value={value} onChange={onChange} />
    </Form.Item>
  );
}

/** Whether a slot of the day holds a lesson or is a break. */
export function KindField({
  value,
  onChange,
}: {
  value: "lesson" | "break";
  onChange: (next: "lesson" | "break") => void;
}) {
  return (
    <Form.Item field="period-kind" label="Type">
      <OptionSelect
        label="Type"
        value={value}
        options={KIND_OPTIONS}
        onChange={(next) => next && onChange(next as "lesson" | "break")}
      />
    </Form.Item>
  );
}
