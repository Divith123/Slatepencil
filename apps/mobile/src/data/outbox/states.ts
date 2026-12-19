import { IllegalTransitionError } from "../errors";

/* An operation is an intent the person made, not a fact. It is only ever `accepted` once the server
   has said so. A timeout is `uncertain`, never a failure: the server may have applied it. */

export type OperationState =
  "draft" | "queued" | "transmitting" | "accepted" | "rejected" | "conflict" | "uncertain";

const NEXT: Record<OperationState, readonly OperationState[]> = {
  draft: ["queued"],
  queued: ["transmitting"],
  // Back to queued only when the request provably never left (no connection).
  transmitting: ["accepted", "rejected", "conflict", "uncertain", "queued"],
  // The receipt query decides: found -> its outcome; never arrived -> queued again.
  uncertain: ["accepted", "rejected", "conflict", "queued"],
  accepted: [],
  rejected: [],
  conflict: [],
};

const TERMINAL: ReadonlySet<OperationState> = new Set(["accepted", "rejected", "conflict"]);

export const canMove = (from: OperationState, to: OperationState): boolean =>
  NEXT[from].includes(to);

export function assertMove(from: OperationState, to: OperationState): void {
  if (!canMove(from, to)) throw new IllegalTransitionError(from, to);
}

export const isTerminal = (state: OperationState): boolean => TERMINAL.has(state);
