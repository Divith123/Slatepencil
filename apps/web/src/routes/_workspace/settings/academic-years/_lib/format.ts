import type { TermStatus, YearStatus } from "./types";

/** What a year's state is called. A completed year is a closed one: it cannot be changed. */
export const YEAR_LABELS: Record<YearStatus, string> = {
  upcoming: "Upcoming",
  current: "Current",
  completed: "Closed",
  archived: "Archived",
};

export const YEAR_COLORS: Record<YearStatus, "gray" | "green" | "pink" | "amber"> = {
  upcoming: "pink",
  current: "green",
  completed: "gray",
  archived: "gray",
};

export const TERM_LABELS: Record<TermStatus, string> = {
  upcoming: "Upcoming",
  active: "Running",
  completed: "Finished",
};

export const TERM_OPTIONS = (Object.keys(TERM_LABELS) as TermStatus[]).map((value) => ({
  value,
  label: TERM_LABELS[value],
}));
