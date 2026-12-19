import { readFromApi } from "@/lib/api/read";
import { PAGE_SIZE, toJournalEntry } from "./accounting-api";
import type { AccountingSummary, Adjustment, JournalEntry, JournalEntryView } from "./types";

export const loadAccountingSummary = () =>
  readFromApi<AccountingSummary | null>(
    "/v1/accounting/summary",
    (p) => p as unknown as AccountingSummary,
    null,
  );

/** The first page of the journal, the current month as the books open. */
export const loadJournal = () =>
  readFromApi<{ entries: JournalEntryView[]; total: number; currency: string; today: string }>(
    `/v1/accounting/journal?limit=${PAGE_SIZE}`,
    (payload) => ({
      entries: ((payload.entries as JournalEntry[]) ?? []).map(toJournalEntry),
      total: Number(payload.total) || 0,
      currency: String(payload.currency ?? "USD"),
      today: String(payload.today ?? ""),
    }),
    { entries: [], total: 0, currency: "USD", today: "" },
  );

/** The adjustment log of the current month, newest first. */
export const loadAdjustments = () =>
  readFromApi<{ adjustments: Adjustment[]; currency: string; today: string }>(
    "/v1/accounting/adjustments",
    (payload) => ({
      adjustments: (payload.adjustments as Adjustment[]) ?? [],
      currency: String(payload.currency ?? "USD"),
      today: String(payload.today ?? ""),
    }),
    { adjustments: [], currency: "USD", today: "" },
  );
