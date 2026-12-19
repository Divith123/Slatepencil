import { createContext, use, useCallback, type ReactNode } from "react";

import {
  DEFAULT_DATE_FORMAT,
  dateOrder,
  formatDateAs,
  type DateFormat,
} from "@/lib/domain/calendar";

const DateFormatContext = createContext<DateFormat>(DEFAULT_DATE_FORMAT);

/** Tells everything below how this institution writes a date (chosen during onboarding). */
export function DateFormatProvider({
  format,
  children,
}: {
  format: DateFormat;
  children: ReactNode;
}) {
  return <DateFormatContext value={format}>{children}</DateFormatContext>;
}

export function useDateFormat(): DateFormat {
  return use(DateFormatContext);
}

/** Writes an ISO date the way this institution does: `formatDate("2014-03-05")`. */
export function useFormatDate(): (iso: string | null) => string {
  const format = useDateFormat();
  return useCallback((iso: string | null) => formatDateAs(iso, format), [format]);
}

/** Which part a typed date starts with, for the `dateFormat` prop of the date pickers. */
export function useDateOrder(): "day-first" | "month-first" | "year-first" {
  return dateOrder(useDateFormat());
}

const PLACEHOLDERS = {
  "day-first": "DD/MM/YYYY",
  "month-first": "MM/DD/YYYY",
  "year-first": "YYYY-MM-DD",
} as const;

/** What a date picker's empty field shows: the shape its typed mask takes for this institution. */
export function useDatePlaceholder(): string {
  return PLACEHOLDERS[useDateOrder()];
}
