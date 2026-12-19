import { assertOfflineAllowed } from "../policy";
import type { Clock, Crypto, Db, Param } from "../ports";
import { assertMove, isTerminal, type OperationState } from "./states";

export interface NewOperation {
  kind: string;
  institutionId: string;
  resourceId: string;
  /** The version of the record the person read; the server compares it on replay. */
  baseVersion?: number | null;
  payload: unknown;
  dependsOn?: readonly string[];
  /** Keep it as a draft: it is not sent until it is queued. */
  draft?: boolean;
}

export interface OperationRow {
  op_id: string;
  kind: string;
  institution_id: string;
  resource_id: string;
  base_version: number | null;
  client_sequence: number;
  depends_on: string;
  payload: string;
  payload_hash: string;
  state: OperationState;
  attempts: number;
  next_attempt_at: number | null;
  last_error: string | null;
  created_at: number;
  updated_at: number;
}

/** What a screen shows for an operation. Never the payload: a list of pending work is not the work. */
export interface OperationView {
  opId: string;
  kind: string;
  resourceId: string;
  state: OperationState;
  attempts: number;
  lastError: string | null;
  createdAt: number;
}

export interface OutboxDeps {
  crypto: Crypto;
  clock: Clock;
}

/** JSON with sorted keys, so the same content always has the same text and the same hash. */
export function canonicalJson(value: unknown): string {
  if (Array.isArray(value)) return `[${value.map(canonicalJson).join(",")}]`;
  if (value !== null && typeof value === "object") {
    const entries = Object.entries(value as Record<string, unknown>)
      .filter(([, item]) => item !== undefined)
      .toSorted(([a], [b]) => (a < b ? -1 : a > b ? 1 : 0));
    return `{${entries.map(([key, item]) => `${JSON.stringify(key)}:${canonicalJson(item)}`).join(",")}}`;
  }
  return JSON.stringify(value) ?? "null";
}

const toView = (row: OperationRow): OperationView => ({
  opId: row.op_id,
  kind: row.kind,
  resourceId: row.resource_id,
  state: row.state,
  attempts: row.attempts,
  lastError: row.last_error,
  createdAt: row.created_at,
});

/**
 * Records an intent in one local transaction: the next sequence number, the operation and its hash
 * are written together or not at all. A kind that is never done offline is refused here, before it
 * can exist in the queue.
 */
export async function enqueue(db: Db, deps: OutboxDeps, input: NewOperation): Promise<string> {
  assertOfflineAllowed(input.kind);
  const opId = deps.crypto.randomId();
  const payload = canonicalJson(input.payload);
  const hash = await deps.crypto.sha256(
    canonicalJson({
      kind: input.kind,
      resourceId: input.resourceId,
      baseVersion: input.baseVersion ?? null,
      payload: input.payload,
    }),
  );
  const now = deps.clock.now();
  await db.transaction(async (tx) => {
    const last = await tx.first<{ last: number | null }>(
      "select max(client_sequence) as last from outbox_operation",
    );
    await tx.run(
      `insert into outbox_operation
         (op_id, kind, institution_id, resource_id, base_version, client_sequence, depends_on,
          payload, payload_hash, state, created_at, updated_at)
       values (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)`,
      [
        opId,
        input.kind,
        input.institutionId,
        input.resourceId,
        input.baseVersion ?? null,
        (last?.last ?? 0) + 1,
        JSON.stringify(input.dependsOn ?? []),
        payload,
        hash,
        input.draft ? "draft" : "queued",
        now,
        now,
      ],
    );
  });
  return opId;
}

/** Moves a draft into the queue. */
export async function queueDraft(db: Db, deps: OutboxDeps, opId: string): Promise<void> {
  await move(db, deps, opId, "queued");
}

export async function load(db: Db, opId: string): Promise<OperationRow | null> {
  return db.first<OperationRow>("select * from outbox_operation where op_id = ?", [opId]);
}

/** Changes an operation's state along the lifecycle, optionally noting why. */
export async function move(
  db: Db,
  deps: OutboxDeps,
  opId: string,
  to: OperationState,
  patch: { error?: string | null; retryAt?: number | null; attempt?: boolean } = {},
): Promise<void> {
  const row = await load(db, opId);
  if (!row) return;
  assertMove(row.state, to);
  const params: Param[] = [
    to,
    patch.attempt ? row.attempts + 1 : row.attempts,
    patch.retryAt ?? null,
    patch.error ?? null,
    deps.clock.now(),
    opId,
  ];
  await db.run(
    "update outbox_operation set state = ?, attempts = ?, next_attempt_at = ?, last_error = ?, updated_at = ? where op_id = ?",
    params,
  );
}

/** The queued operations that are due and whose dependencies have finished, in the device's order. */
export async function due(db: Db, now: number, limit: number): Promise<OperationRow[]> {
  const queued = await db.all<OperationRow>(
    `select * from outbox_operation
      where state = 'queued' and (next_attempt_at is null or next_attempt_at <= ?)
      order by client_sequence`,
    [now],
  );
  const ready: OperationRow[] = [];
  for (const row of queued) {
    const deps = JSON.parse(row.depends_on) as string[];
    let waiting = false;
    for (const dep of deps) {
      const earlier = await load(db, dep);
      if (earlier && !isTerminal(earlier.state)) waiting = true;
    }
    if (!waiting) ready.push(row);
    if (ready.length >= limit) break;
  }
  return ready;
}

export async function list(db: Db): Promise<OperationView[]> {
  const rows = await db.all<OperationRow>(
    "select * from outbox_operation order by client_sequence desc limit 200",
  );
  return rows.map(toView);
}

/** The backoff before an operation is tried again after a failure that is not the server's answer. */
export function backoff(attempts: number, jitter: number): number {
  const base = Math.min(5 * 60_000, 2_000 * 2 ** Math.min(attempts, 8));
  return Math.round(base * (0.75 + 0.5 * jitter));
}
