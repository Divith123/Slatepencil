import { type InputHTMLAttributes } from "react";

import { type DateTimePickerCalendarProps } from "./DateTimePickerCalendarProps";

export type DateTimePickerProps = Pick<
  DateTimePickerCalendarProps,
  | "weekStartsOn"
  | "dateFormat"
  | "timeFormat"
  | "locale"
  | "timeZoneLabel"
  | "minDate"
  | "maxDate"
  | "clear"
  | "clearLabel"
  | "previousLabel"
  | "nextLabel"
  | "monthYearLabel"
> & {
  /** Selected date and time, or null when empty. */
  value?: Date | null;
  /** Called when a day is picked, the time is changed or the value is cleared. */
  onChange?: (value: Date | null) => void;
  disabled?: boolean;
  placeholder?: string;
  size?: "sm" | "md";
  invalid?: boolean;
  name?: string;
  id?: string;
  "aria-label"?: string;
  inputProps?: Omit<InputHTMLAttributes<HTMLInputElement>, "value" | "onChange" | "size">;
  className?: string;
};
