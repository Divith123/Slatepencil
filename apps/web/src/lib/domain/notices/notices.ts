/**
 * Notice types shared by the API (which returns them) and the web app (which consumes them).
 * Keeping one definition means the two can never drift.
 */

/** Who a notice is for: the people who run the institution, the guardians of its students, or both. */
export type NoticeAudience = "staff" | "guardians" | "all";

/** Whether a notice is a draft, on show, or past the day it was meant to end. */
export type NoticeStatus = "draft" | "published" | "expired";

/** The class reference embedded in a notice DTO. */
interface NoticeClassRef {
  id: string;
  name: string;
}

/** A notice as it crosses the API: what the web and mobile apps render. */
export interface NoticeDto {
  id: string;
  title: string;
  body: string;
  audience: NoticeAudience;
  allClasses: boolean;
  classes: NoticeClassRef[];
  pinned: boolean;
  status: NoticeStatus;
  /** An ISO timestamp, or null while it is a draft. */
  publishedAt: string | null;
  /** `YYYY-MM-DD` on the institution's calendar, or null while it is a draft. */
  publishedOn: string | null;
  /** `YYYY-MM-DD`, or null for no end. */
  expiresOn: string | null;
  createdById: string | null;
  createdByName: string;
  /** How many people it reaches: staff and guardians it is addressed to. */
  reach: number;
  /** Whether the person asking may change or remove it. */
  canManage: boolean;
  /** Whether every reader is asked to confirm they have read it. */
  requireAcknowledgement: boolean;
  /** Counts up each time a published notice's title or message changes, so a confirmation says which words it was for. */
  revision: number;
  /** Whether the viewer is among those asked to confirm it, and has not yet. */
  asksMe: boolean;
  /** When the viewer confirmed the current words, if they did. */
  acknowledgedAt: string | null;
}

/** Where one person stands on a notice that may ask for confirmation. */
export type ReceiptState = "waiting" | "read" | "acknowledged" | "earlier";

type RecipientKind = "staff" | "family";

/** What is kept of one person's reading of a notice. */
export interface ReceiptFacts {
  readAt: Date | string | null;
  readRevision: number | null;
  acknowledgedAt: Date | string | null;
  acknowledgedRevision: number | null;
}

/**
 * Where a person stands. Confirming counts only for the words as they are now: someone who
 * confirmed an earlier version is `earlier`, and is asked again. A notice that does not ask for
 * confirmation has only waiting and read.
 */
export function receiptState(
  receipt: ReceiptFacts | null,
  revision: number,
  requiresAcknowledgement: boolean,
): ReceiptState {
  if (receipt === null || (receipt.readAt === null && receipt.acknowledgedAt === null)) {
    return "waiting";
  }
  if (!requiresAcknowledgement) return "read";
  if (receipt.acknowledgedAt !== null) {
    return (receipt.acknowledgedRevision ?? 0) >= revision ? "acknowledged" : "earlier";
  }
  return "read";
}

interface ReceiptDto {
  userId: string;
  name: string;
  kind: RecipientKind;
  state: ReceiptState;
  readAt: string | null;
  acknowledgedAt: string | null;
}

/** How many of a group were addressed, have opened the notice, and have confirmed it. */
export interface ReachTally {
  target: number;
  read: number;
  acknowledged: number;
}

export interface NoticeReachDto {
  requireAcknowledgement: boolean;
  revision: number;
  staff: ReachTally;
  families: ReachTally;
  /** Guardians addressed who have no account in the portal, so cannot read it at all. */
  withoutAccount: number;
  /** The last time the people who had not confirmed were reminded. */
  remindedAt: string | null;
  people: ReceiptDto[];
  total: number;
}

/** The share of the people addressed who have done what was asked: opened it, or confirmed it where that is asked. */
export function reachedShare(tally: ReachTally, requiresAcknowledgement: boolean): number | null {
  if (tally.target === 0) return null;
  const done = requiresAcknowledgement ? tally.acknowledged : tally.read;
  return Math.round((done / tally.target) * 100);
}

export const RECEIPT_LABEL: Record<ReceiptState, string> = {
  waiting: "Has not opened it",
  read: "Opened it",
  acknowledged: "Confirmed",
  earlier: "Confirmed an earlier version",
};
