export type PeriodId = "" | "today" | "week" | "month" | "last-month" | "year";

export const PERIODS: { id: PeriodId; label: string }[] = [
  { id: "", label: "All time" },
  { id: "today", label: "Today" },
  { id: "week", label: "Last 7 days" },
  { id: "month", label: "This month" },
  { id: "last-month", label: "Last month" },
  { id: "year", label: "This year" },
];

export const PERIOD_LABELS = Object.fromEntries(
  PERIODS.map((period) => [period.id, period.label]),
) as Record<PeriodId, string>;

const pad = (value: number) => String(value).padStart(2, "0");
const isoOf = (date: Date) =>
  `${date.getUTCFullYear()}-${pad(date.getUTCMonth() + 1)}-${pad(date.getUTCDate())}`;

/**
 * The first and last day of a period counted back from `today` (`YYYY-MM-DD`), both included.
 * "All time" has no bounds.
 */
export function periodRange(id: PeriodId, today: string): { from: string; to: string } {
  if (id === "") return { from: "", to: "" };
  const [year = 0, month = 1, day = 1] = today.split("-").map(Number);
  const now = new Date(Date.UTC(year, month - 1, day));
  switch (id) {
    case "today":
      return { from: today, to: today };
    case "week":
      return { from: isoOf(new Date(Date.UTC(year, month - 1, day - 6))), to: today };
    case "month":
      return { from: isoOf(new Date(Date.UTC(year, month - 1, 1))), to: today };
    case "last-month":
      return {
        from: isoOf(new Date(Date.UTC(year, month - 2, 1))),
        // Day 0 of this month is the last day of the one before.
        to: isoOf(new Date(Date.UTC(now.getUTCFullYear(), now.getUTCMonth(), 0))),
      };
    case "year":
      return { from: `${year}-01-01`, to: today };
  }
}
