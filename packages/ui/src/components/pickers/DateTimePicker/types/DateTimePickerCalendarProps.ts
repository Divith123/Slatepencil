import { type DateFormat, type TimeFormat } from "../../internal/dateTimeFormat";

export type DateTimePickerCalendarProps = {
  /** Selected date and time, in the user's local time, or null when empty. The calendar opens on now when null. */
  value: Date | null;
  /** Called on every change: a typed date or time, a month or year change, or a picked day. */
  onChange?: (value: Date | null) => void;
  /** Called with the day the user picks in the grid, keeping the time of day. */
  onSelect?: (value: Date) => void;
  /** Shows the Clear row under the calendar. */
  clear?: "allowed" | "none";
  onClear?: () => void;
  /** First day of the week: 0 is Sunday. */
  weekStartsOn?: 0 | 1 | 2 | 3 | 4 | 5 | 6;
  dateFormat?: DateFormat;
  timeFormat?: TimeFormat;
  /** BCP 47 locale used for month names. */
  locale?: string;
  /** Short label of the time zone the times are in, such as `IST`, shown after the typed field. */
  timeZoneLabel?: string;
  minDate?: Date;
  maxDate?: Date;
  clearLabel?: string;
  previousLabel?: string;
  nextLabel?: string;
  monthYearLabel?: string;
};
