"use client";

import { format, isValid, parse } from "date-fns";
import { useRef } from "react";
import { IMask, useIMask } from "react-imask";

import {
  DATE_BLOCKS,
  MAX_DATE,
  MIN_DATE,
  getDateTimeMask,
  getDateTimePattern,
  getTimeBlocks,
  type DateFormat,
  type TimeFormat,
} from "../../internal/dateTimeFormat";
import { useExternalMaskValue } from "../../internal/useExternalMaskValue";

import { dateTimePickerRecipe } from "../DateTimePicker.classes";

const styles = dateTimePickerRecipe();

type DateTimePickerInputProps = {
  value: Date | null;
  onChange?: (value: Date | null) => void;
  readOnly?: boolean;
  dateFormat: DateFormat;
  timeFormat: TimeFormat;
  timeZoneLabel?: string;
};

/** The masked date and time field shown at the top of the calendar. */
export const DateTimePickerInput = ({
  value,
  onChange,
  readOnly,
  dateFormat,
  timeFormat,
  timeZoneLabel,
}: DateTimePickerInputProps) => {
  const pattern = getDateTimePattern(dateFormat, timeFormat);
  const text = value && isValid(value) ? format(value, pattern) : "";
  const emitted = useRef<string | null>(null);

  const { ref, setValue } = useIMask(
    {
      // imask maps the `Date` constructor to its date mask; its typings only list the class.
      mask: Date as unknown as typeof IMask.MaskedDate,
      pattern: getDateTimeMask(dateFormat, timeFormat),
      blocks: { ...DATE_BLOCKS, ...getTimeBlocks(timeFormat) },
      min: MIN_DATE,
      max: MAX_DATE,
      format: (typed: Date | null) => (typed && isValid(typed) ? format(typed, pattern) : ""),
      parse: (typedText: string) => {
        const parsed = parse(typedText, pattern, new Date());
        return isValid(parsed) ? parsed : null;
      },
      lazy: false,
      autofix: false,
    },
    {
      defaultValue: text || undefined,
      onComplete: (typedText) => {
        const parsed = parse(typedText, pattern, new Date());
        if (!isValid(parsed)) return;
        emitted.current = typedText;
        onChange?.(parsed);
      },
    },
  );
  useExternalMaskValue(text, setValue, emitted);

  return (
    <div className={styles.inputContainer}>
      <input
        ref={ref as React.RefObject<HTMLInputElement>}
        className={styles.input}
        type="text"
        inputMode="numeric"
        readOnly={readOnly}
        aria-label="Date and time"
        onChange={() => {}}
      />
      {timeZoneLabel ? <span className={styles.zone}>{timeZoneLabel}</span> : null}
    </div>
  );
};
