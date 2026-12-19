"use client";

import { TimeInput } from "./internal/TimeInput";
import { type TimePickerProps } from "./types/TimePickerProps";

/** A masked time field with a clock icon. Type the time in the chosen clock. */
export const TimePicker = ({
  value = null,
  onChange,
  timeFormat = "24h",
  disabled,
  placeholder,
  invalid,
  name,
  id,
  "aria-label": ariaLabel,
  inputProps,
  className,
}: TimePickerProps) => (
  <TimeInput
    value={value}
    onChange={onChange}
    timeFormat={timeFormat}
    disabled={disabled}
    placeholder={placeholder}
    invalid={invalid}
    name={name}
    id={id ?? inputProps?.id}
    aria-label={ariaLabel ?? inputProps?.["aria-label"]}
    className={className}
  />
);
