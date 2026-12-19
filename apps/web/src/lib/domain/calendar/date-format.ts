/**
 * How an institution writes a calendar date, chosen during onboarding. The API accepts only these;
 * the web app writes every numeric date with the institution's choice.
 */
export const DATE_FORMATS = [
  "DD/MM/YYYY",
  "MM/DD/YYYY",
  "YYYY-MM-DD",
  "DD-MM-YYYY",
  "YYYY/MM/DD",
  "D/M/YY",
] as const;

export type DateFormat = (typeof DATE_FORMATS)[number];

export const DEFAULT_DATE_FORMAT: DateFormat = "DD/MM/YYYY";

export const isDateFormat = (value: unknown): value is DateFormat =>
  typeof value === "string" && (DATE_FORMATS as readonly string[]).includes(value);

/** The saved choice, or the default for a missing or unknown one. */
export const readDateFormat = (value: unknown): DateFormat =>
  isDateFormat(value) ? value : DEFAULT_DATE_FORMAT;

/** Which part a date starts with, for date fields that take typed input. */
export function dateOrder(format: DateFormat): "day-first" | "month-first" | "year-first" {
  if (format.startsWith("Y")) return "year-first";
  if (format.startsWith("M")) return "month-first";
  return "day-first";
}

/** `2014-03-05` in the given format (`05/03/2014` by default); anything else as an empty string. */
export function formatDateAs(iso: string | null, format: DateFormat = DEFAULT_DATE_FORMAT): string {
  const match = iso ? /^(\d{4})-(\d{2})-(\d{2})/.exec(iso) : null;
  if (!match) return "";
  const [, year = "", month = "", day = ""] = match;
  switch (format) {
    case "DD/MM/YYYY":
      return `${day}/${month}/${year}`;
    case "MM/DD/YYYY":
      return `${month}/${day}/${year}`;
    case "YYYY-MM-DD":
      return `${year}-${month}-${day}`;
    case "DD-MM-YYYY":
      return `${day}-${month}-${year}`;
    case "YYYY/MM/DD":
      return `${year}/${month}/${day}`;
    case "D/M/YY":
      return `${Number(day)}/${Number(month)}/${year.slice(2)}`;
  }
}
