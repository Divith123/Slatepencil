import { addDays } from "@/lib/time/dates";

/** The next term to offer in a year: where the last one ended, about three months long, kept inside the year. */
export interface TermDraft {
  name: string;
  startDate: string;
  endDate: string;
}

/** `value` moved on by `months`, to the same day of the month or the last one if there is no such day. */
const addMonths = (value: string, months: number) => {
  const [year = 0, month = 1, day = 1] = value.split("-").map(Number);
  // The last day of the month asked for, to keep a 31st from spilling into the month after.
  const last = new Date(Date.UTC(year, month - 1 + months + 1, 0));
  const kept = Math.min(day, last.getUTCDate());
  return addDays(
    `${last.getUTCFullYear()}-${String(last.getUTCMonth() + 1).padStart(2, "0")}-01`,
    kept - 1,
  );
};

export function nextTerm(
  year: { startDate: string; endDate: string },
  terms: readonly { endDate: string }[],
  /** The institution's word for one: "Term", "Semester", "Quarter". */
  word = "Term",
): TermDraft | null {
  const last = terms.reduce<string | null>(
    (latest, term) => (latest === null || term.endDate > latest ? term.endDate : latest),
    null,
  );
  const startDate = last === null ? year.startDate : addDays(last, 1);
  if (startDate > year.endDate) return null;
  const roughEnd = addDays(addMonths(startDate, 3), -1);
  return {
    name: `${word} ${terms.length + 1}`,
    startDate,
    endDate: roughEnd > year.endDate ? year.endDate : roughEnd,
  };
}
