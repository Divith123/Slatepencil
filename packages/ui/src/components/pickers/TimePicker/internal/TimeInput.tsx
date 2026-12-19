"use client";

import { useRef } from "react";
import { useIMask } from "react-imask";

import { IconClock } from "../../../../icons";
import {
  formatTime,
  fromTimeValue,
  getTimeBlocks,
  getTimeMask,
  parseTime,
  toTimeValue,
  type TimeFormat,
} from "../../internal/dateTimeFormat";
import { useExternalMaskValue } from "../../internal/useExternalMaskValue";

import { timePickerRecipe } from "../TimePicker.classes";

const styles = timePickerRecipe();

type TimeInputProps = {
  /** Time as 24-hour `HH:mm`, or null. */
  value: string | null;
  onChange?: (value: string | null) => void;
  timeFormat: TimeFormat;
  disabled?: boolean;
  placeholder?: string;
  invalid?: boolean;
  name?: string;
  id?: string;
  "aria-label"?: string;
  className?: string;
};

/** A clock icon and a masked time field, as used in the calendar header and by `TimePicker`. */
export const TimeInput = ({
  value,
  onChange,
  timeFormat,
  disabled,
  placeholder,
  invalid,
  name,
  id,
  "aria-label": ariaLabel,
  className,
}: TimeInputProps) => {
  const parts = value ? fromTimeValue(value) : null;
  const text = parts ? formatTime(parts, timeFormat) : "";
  const emitted = useRef<string | null>(null);

  const { ref, setValue } = useIMask(
    {
      mask: getTimeMask(timeFormat),
      blocks: getTimeBlocks(timeFormat),
      lazy: false,
      autofix: true,
    },
    {
      defaultValue: text || undefined,
      onComplete: (typedText) => {
        const typed = parseTime(typedText, timeFormat);
        if (!typed) return;
        emitted.current = typedText;
        onChange?.(toTimeValue(typed));
      },
    },
  );
  useExternalMaskValue(text, setValue, emitted);

  return (
    <div
      className={className ? `${styles.container} ${className}` : styles.container}
      data-invalid={invalid || undefined}
    >
      <span className={styles.icon} aria-hidden>
        <IconClock size={16} />
      </span>
      <input
        ref={ref as React.RefObject<HTMLInputElement>}
        className={styles.input}
        type="text"
        inputMode="numeric"
        disabled={disabled}
        name={name}
        id={id}
        aria-label={ariaLabel}
        aria-invalid={invalid || undefined}
        placeholder={placeholder ?? (timeFormat === "12h" ? "HH:mm AA" : "HH:mm")}
        onChange={() => {}}
      />
    </div>
  );
};
