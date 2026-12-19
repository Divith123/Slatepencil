import { apiArea } from "@/lib/api/client";
import { pageQuery, type Page } from "@/lib/lists/paged-list";
import type { AccountingSummary, Adjustment, JournalEntry, JournalEntryView } from "./types";

const FALLBACK = "Something went wrong. Try again.";
export const PAGE_SIZE = 100;

const send = apiArea("/v1/accounting", FALLBACK);

/** The period a read covers. Blank bounds mean the API's own default, the current month. */
export interface PeriodQuery {
  from: string;
  to: string;
}

export async function fetchSummary(period: PeriodQuery): Promise<AccountingSummary> {
  return (await (await send(`/summary${bounds(period)}`)).json()) as AccountingSummary;
}

/** The entry as the API sends it, which the list opens by the fee record it came from. */
export const toJournalEntry = (entry: JournalEntry): JournalEntryView =>
  Object.assign(entry, { id: entry.sourceId });

export async function fetchJournal(
  period: PeriodQuery,
  offset: number,
  signal?: AbortSignal,
): Promise<Page<JournalEntryView>> {
  const response = await send(
    `/journal?${pageQuery({ from: period.from, to: period.to }, PAGE_SIZE, offset)}`,
    { signal },
  );
  const page = (await response.json()) as { entries: JournalEntry[]; total: number };
  return {
    items: (page.entries ?? []).map(toJournalEntry),
    total: page.total,
  };
}

export async function fetchAdjustments(
  period: PeriodQuery,
): Promise<{ adjustments: Adjustment[]; currency: string; today: string }> {
  return (await (await send(`/adjustments${bounds(period)}`)).json()) as {
    adjustments: Adjustment[];
    currency: string;
    today: string;
  };
}

/** The period as an address query, leaving out the bounds that are not set. */
function bounds(period: PeriodQuery): string {
  const query = new URLSearchParams();
  if (period.from !== "") query.set("from", period.from);
  if (period.to !== "") query.set("to", period.to);
  const text = query.toString();
  return text === "" ? "" : `?${text}`;
}
