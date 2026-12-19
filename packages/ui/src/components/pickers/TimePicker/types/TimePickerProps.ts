import { type InputHTMLAttributes } from "react";

import { type TimeFormat } from "../../internal/dateTimeFormat";

export type TimePickerProps = {
  /** Selected time as `HH:mm` (24-hour), or null when empty. */
  value?: string | null;
  /** Called with `HH:mm` once a complete, valid time is typed. */
  onChange?: (value: string | null) => void;
  /** Clock shown and typed: 24-hour (`13:30`) or 12-hour (`01:30 PM`). */
  timeFormat?: TimeFormat;
  disabled?: boolean;
  placeholder?: string;
  invalid?: boolean;
  name?: string;
  id?: string;
  "aria-label"?: string;
  /** Only `id` and `aria-label` reach the input; set the others through the named props. */
  inputProps?: Pick<InputHTMLAttributes<HTMLInputElement>, "id" | "aria-label">;
  className?: string;
};
