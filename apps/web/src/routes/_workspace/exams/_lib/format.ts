import { DEFAULT_DATE_FORMAT, formatDateAs, type DateFormat } from "@/lib/domain/calendar";
import type { ExamProgress, ExamStatus, Mark, ScaleId } from "./types";

export const STATUS_LABELS: Record<ExamStatus, string> = {
  draft: "Draft",
  published: "Published",
};

export const STATUSES: readonly ExamStatus[] = ["draft", "published"];

export const SCALE_LABELS: Record<ScaleId, string> = {
  letter: "Letter grades (A+ to F)",
  points10: "10-point grades",
  gpa4: "Grade points out of 4",
  percent: "Percentage only",
};

/** Marks as they are typed and read: 88, 39.5, or A for an absence. Nothing recorded is empty. */
export function markText(mark: Mark | undefined): string {
  if (!mark) return "";
  if (mark.absent) return "A";
  return mark.marks === null ? "" : String(mark.marks);
}

/** `59.5%`, without a trailing zero. */
export const percentText = (percent: number): string => `${Number(percent.toFixed(1))}%`;

/** How far the marking has got, in words: "18 of 24 marks in", or "Not started". */
export function progressText({ entered, expected }: ExamProgress): string {
  if (expected === 0) return "";
  if (entered === 0) return "Not started";
  if (entered >= expected) return "All marks in";
  return `${entered} of ${expected} marks in`;
}

/** The dates of an exam: "12/12/2026", or "12/12/2026 to 20/12/2026"; empty when it has none. */
export function examDates(
  start: string | null,
  end: string | null,
  format: DateFormat = DEFAULT_DATE_FORMAT,
): string {
  if (start && end && start !== end) {
    return `${formatDateAs(start, format)} to ${formatDateAs(end, format)}`;
  }
  const only = start ?? end;
  return only ? formatDateAs(only, format) : "";
}

/**
 * Why the results cannot be published yet, in the institution's own words, or null when they can.
 * The server decides in the end; this only lets the button say so before it is pressed.
 */
export function publishHint(
  { papers, students, entered, expected }: ExamProgress,
  words: { subject: string; person: string },
): string | null {
  if (papers === 0) return `Add the ${words.subject} that were examined first.`;
  if (students === 0) return `There are no ${words.person} in this group yet.`;
  const missing = expected - entered;
  if (missing <= 0) return null;
  return `${missing} ${missing === 1 ? "mark is" : "marks are"} still to be entered. Enter every mark, or A for an absence.`;
}
