import { type InputHTMLAttributes } from "react";

import { type DatePickerCalendarProps } from "./DatePickerCalendarProps";

export type DatePickerProps = Pick<
  DatePickerCalendarProps,
  | "weekStartsOn"
  | "dateFormat"
  | "locale"
  | "minDate"
  | "maxDate"
  | "disabledDates"
  | "clear"
  | "clearLabel"
  | "previousLabel"
  | "nextLabel"
> & {
  /** Selected day as `YYYY-MM-DD`, or null when empty. */
  value?: string | null;
  /** Called when a day is picked or the date is cleared. */
  onChange?: (value: string | null) => void;
  disabled?: boolean;
  placeholder?: string;
  size?: "sm" | "md";
  invalid?: boolean;
  name?: string;
  id?: string;
  "aria-label"?: string;
  /** Extra props forwarded to the underlying input (e.g. aria-describedby). */
  inputProps?: Omit<InputHTMLAttributes<HTMLInputElement>, "value" | "onChange" | "size">;
  className?: string;
};
