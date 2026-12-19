import type { Applicant, ApplicantStage } from "./types";

/** What the board holds for one stage: the records loaded so far, and how many there are in all. */
export interface StageColumn {
  items: Applicant[];
  total: number;
  loading: boolean;
}

export type Columns = Record<ApplicantStage, StageColumn>;

export const emptyColumn = (): StageColumn => ({ items: [], total: 0, loading: false });

/** The records of a column with one replaced or removed, and its count kept honest. */
function without(column: StageColumn, id: string): StageColumn {
  return {
    ...column,
    items: column.items.filter((item) => item.id !== id),
    // A record not loaded yet still counts, so the count falls whether or not it was on screen.
    total: Math.max(0, column.total - 1),
  };
}

/**
 * The board after a record has moved: gone from the column it left and at the top of the one it
 * joined, with the counts of both following. The record is the one the server returned, so what it
 * can do next (`nextStages`) is up to date.
 */
export function withMoved(columns: Columns, moved: Applicant, from: ApplicantStage): Columns {
  if (from === moved.stage) return withChanged(columns, moved);
  return {
    ...columns,
    [from]: without(columns[from], moved.id),
    [moved.stage]: {
      ...columns[moved.stage],
      items: [moved, ...columns[moved.stage].items.filter((item) => item.id !== moved.id)],
      total: columns[moved.stage].total + 1,
    },
  };
}

/** The board after a record changed without changing stage, such as a new phone number. */
export function withChanged(columns: Columns, changed: Applicant): Columns {
  const column = columns[changed.stage];
  if (!column.items.some((item) => item.id === changed.id)) return columns;
  return {
    ...columns,
    [changed.stage]: {
      ...column,
      items: column.items.map((item) => (item.id === changed.id ? changed : item)),
    },
  };
}

/** The board after records were deleted, wherever they were. */
export function withoutRecords(columns: Columns, ids: readonly string[]): Columns {
  const gone = new Set(ids);
  const next = { ...columns };
  for (const stage of Object.keys(columns) as ApplicantStage[]) {
    const column = columns[stage];
    const removed = column.items.filter((item) => gone.has(item.id)).length;
    if (removed > 0) {
      next[stage] = {
        ...column,
        items: column.items.filter((item) => !gone.has(item.id)),
        total: Math.max(0, column.total - removed),
      };
    }
  }
  return next;
}

/** Pages are appended without showing a record twice, as can happen when one moved while loading. */
export function withPage(column: StageColumn, page: Applicant[], total: number): StageColumn {
  const have = new Set(column.items.map((item) => item.id));
  return {
    items: [...column.items, ...page.filter((item) => !have.has(item.id))],
    total,
    loading: false,
  };
}

/** Whole days since a `YYYY-MM-DD` date, counted at noon so daylight saving cannot add or lose one. */
export function daysSince(date: string, now: Date = new Date()): number {
  const then = new Date(`${date}T12:00:00`);
  const today = new Date(now.getFullYear(), now.getMonth(), now.getDate(), 12);
  return Math.max(0, Math.round((today.getTime() - then.getTime()) / 86_400_000));
}

/** "today", "1 day", "12 days": how long a record has been where it is. */
export function ageText(days: number): string {
  if (days === 0) return "today";
  return days === 1 ? "1 day" : `${days} days`;
}

/** The date a record reached its stage: the day of the step that put it there, else the enquiry. */
export function sinceWhen(applicant: Applicant): string {
  if (applicant.stage === "applied" && applicant.appliedOn) return applicant.appliedOn;
  if ((applicant.stage === "offered" || applicant.stage === "accepted") && applicant.offeredOn) {
    return applicant.offeredOn;
  }
  return applicant.enquiredOn;
}
