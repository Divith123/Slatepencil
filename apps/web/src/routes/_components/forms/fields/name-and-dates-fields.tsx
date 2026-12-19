import type { Ref } from "react";

import { DatePicker, Input, Form } from "@repo/ui";
import { useDateOrder, useDatePlaceholder } from "@/lib/time/date-format-context";

/**
 * The first three fields of a form for something that has a name and runs from one day to
 * another: an exam, an academic year.
 */
export function NameAndDatesFields({
  nameLabel,
  namePlaceholder,
  maxLength,
  name,
  onName,
  start,
  onStart,
  end,
  onEnd,
  firstRef,
}: {
  /** Names the text box for assistive technology: "Exam name". */
  nameLabel: string;
  namePlaceholder: string;
  maxLength: number;
  name: string;
  onName: (next: string) => void;
  start: string | null;
  onStart: (next: string | null) => void;
  end: string | null;
  onEnd: (next: string | null) => void;
  /** Takes the cursor when the form opens. */
  firstRef: Ref<HTMLInputElement>;
}) {
  const dateOrder = useDateOrder();
  const datePlaceholder = useDatePlaceholder();
  return (
    <>
      <Form.Item field="name-dates-name" label="Name">
        <Input
          ref={firstRef}
          autoComplete="off"
          aria-label={nameLabel}
          placeholder={namePlaceholder}
          maxLength={maxLength}
          value={name}
          onValueChange={onName}
        />
      </Form.Item>
      {(
        [
          ["Starts", start, onStart],
          ["Ends", end, onEnd],
        ] as const
      ).map(([label, value, onChange]) => (
        <Form.Item field={`name-dates-${label.toLowerCase()}`} key={label} label={label}>
          <DatePicker
            dateFormat={dateOrder}
            aria-label={label}
            placeholder={datePlaceholder}
            value={value}
            onChange={onChange}
          />
        </Form.Item>
      ))}
    </>
  );
}
