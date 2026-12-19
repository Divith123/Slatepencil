"use client";

import { format, isValid, parse } from "date-fns";
import { useRef } from "react";
import { IMask, useIMask } from "react-imask";

import {
  DATE_BLOCKS,
  MAX_DATE,
  MIN_DATE,
  fromISODate,
  getDateMask,
  getDatePattern,
  toISODate,
  type DateFormat,
} from "../../internal/dateTimeFormat";
import { useExternalMaskValue } from "../../internal/useExternalMaskValue";

import { datePickerRecipe } from "../DatePicker.classes";

const styles = datePickerRecipe();

type DatePickerInputProps = {
  /** Date as `YYYY-MM-DD`, or null when empty. */
  value: string | null;
  /** Called with the ISO date once the typed date is complete and valid. */
  onChange?: (value: string | null) => void;
  /** Called when Enter is pressed in the field, to confirm the date that is showing. */
  onSubmit?: () => void;
  readOnly?: boolean;
  dateFormat?: DateFormat;
  /** `transparent` drops the divider and padding, for use inside another surface. */
  variant?: "default" | "transparent";
  "aria-label"?: string;
};

/** The masked date field shown at the top of the calendar. */
export const DatePickerInput = ({
  value,
  onChange,
  onSubmit,
  readOnly = false,
  dateFormat = "month-first",
  variant = "default",
  "aria-label": ariaLabel = "Date",
}: DatePickerInputProps) => {
  const pattern = getDatePattern(dateFormat);
  const date = value ? fromISODate(value) : null;
  const text = date ? format(date, pattern) : "";
  const emitted = useRef<string | null>(null);

  const { ref, setValue } = useIMask(
    {
      // imask maps the `Date` constructor to its date mask; its typings only list the class.
      mask: Date as unknown as typeof IMask.MaskedDate,
      pattern: getDateMask(dateFormat),
      blocks: DATE_BLOCKS,
      min: MIN_DATE,
      max: MAX_DATE,
      format: (typed: Date | null) => (typed && isValid(typed) ? format(typed, pattern) : ""),
      parse: (typedText: string) => {
        const parsed = parse(typedText, pattern, new Date());
        return isValid(parsed) ? parsed : null;
      },
      lazy: false,
      autofix: true,
    },
    {
      defaultValue: text || undefined,
      onComplete: (typedText) => {
        const parsed = parse(typedText, pattern, new Date());
        emitted.current = typedText;
        onChange?.(isValid(parsed) ? toISODate(parsed) : null);
      },
    },
  );
  useExternalMaskValue(text, setValue, emitted);

  return (
    <div className={styles.inputContainer} data-variant={variant}>
      <input
        ref={ref as React.RefObject<HTMLInputElement>}
        className={styles.input}
        type="text"
        inputMode="numeric"
        readOnly={readOnly}
        aria-label={ariaLabel}
        onChange={() => {}}
        onKeyDown={(event) => {
          if (event.key !== "Enter") return;
          event.preventDefault();
          onSubmit?.();
        }}
      />
    </div>
  );
};
