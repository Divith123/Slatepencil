import { type DateFormat } from "../../internal/dateTimeFormat";

export type DatePickerCalendarProps = {
  /** Selected day as `YYYY-MM-DD`, or null when empty. The calendar opens on today when null. */
  value: string | null;
  /** Called on every change: a typed date, a month or year change, or a picked day. */
  onChange?: (value: string | null) => void;
  /** Called with the day the user picks in the grid, or confirms by pressing Enter in the typed field. */
  onSelect?: (value: string) => void;
  /** Shows the Clear row under the calendar. */
  clear?: "allowed" | "none";
  onClear?: () => void;
  /** First day of the week: 0 is Sunday. */
  weekStartsOn?: 0 | 1 | 2 | 3 | 4 | 5 | 6;
  /** Order of day, month and year in the typed field. */
  dateFormat?: DateFormat;
  /** BCP 47 locale used for month names. */
  locale?: string;
  /** Earliest pickable day, as `YYYY-MM-DD`. */
  minDate?: string;
  /** Latest pickable day, as `YYYY-MM-DD`. */
  maxDate?: string;
  /** Days that cannot be picked, as `YYYY-MM-DD`. */
  disabledDates?: readonly string[];
  clearLabel?: string;
  previousLabel?: string;
  nextLabel?: string;
};
