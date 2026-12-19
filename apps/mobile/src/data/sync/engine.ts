import { backoff, due, move, type OperationRow, type OutboxDeps } from "../outbox/outbox";
import { VIEWS, type ViewName } from "../policy";
import type { Clock, Crypto, Db, Files } from "../ports";
import { purgeResource } from "./purge";

/* The device's half of the sync protocol:
     upload  - resolve what is `uncertain` by asking for its receipt, then send queued operations
     download - bootstrap a view, then read its changes from the cursor; tombstones purge. */

export interface SyncSession {
  subjectId: string;
  workspaceId: string;
  /** Calls the API with the person's session; throws when there is no connection. */
  fetchJson(path: string, init?: RequestInit): Promise<Response>;
  /** The native capabilities of the installed binary; sent along so nothing assumes more. */
  capabilityVersion?: number;
  /** The views to hold; default all. A view the server refuses is skipped. */
  views?: readonly ViewName[];
}

export interface SyncDeps extends OutboxDeps {
  db: Db;
  crypto: Crypto;
  clock: Clock;
  files?: Files;
}

export interface SyncResult {
  reason: string;
  uploaded: number;
  accepted: number;
  rejected: number;
  conflicts: number;
  uncertain: number;
  views: Record<string, "bootstrapped" | "changed" | "unchanged" | "refused" | "offline">;
  purged: number;
  /** Set when the server will not talk until the person signs in again. */
  blocked?: "auth";
  offline: boolean;
}

interface Receipt {
  opId: string;
  outcome: "accepted" | "rejected" | "conflict";
  detail: unknown;
  serverRevision: number | null;
}

type Reply =
  | { ok: true; status: number; body: unknown }
  | { ok: false; status: number; body: unknown }
  | "offline";

const BATCH = 50;
const TIMEOUT_MS = 20_000;

async function call(session: SyncSession, path: string, init?: RequestInit): Promise<Reply> {
  const signal =
    typeof AbortSignal.timeout === "function" ? AbortSignal.timeout(TIMEOUT_MS) : undefined;
  try {
    const response = await session.fetchJson(path, { ...init, signal });
    const body: unknown = await response.json().catch(() => null);
    return { ok: response.ok, status: response.status, body };
  } catch {
    return "offline";
  }
}

const problemCode = (body: unknown): string | null =>
  typeof body === "object" && body !== null && "code" in body
    ? String((body as { code: unknown }).code)
    : null;

async function applyReceipt(deps: SyncDeps, receipt: Receipt, tally: SyncResult): Promise<void> {
  const { db, clock } = deps;
  await db.run(
    `insert into operation_receipt (op_id, outcome, detail, server_revision, received_at) values (?, ?, ?, ?, ?)
     on conflict (op_id) do nothing`,
    [
      receipt.opId,
      receipt.outcome,
      JSON.stringify(receipt.detail ?? {}),
      receipt.serverRevision,
      clock.now(),
    ],
  );
  const row = await db.first<{ state: string }>(
    "select state from outbox_operation where op_id = ?",
    [receipt.opId],
  );
  if (!row) return;
  const detail = receipt.detail as { message?: string } | null;
  await move(db, deps, receipt.opId, receipt.outcome, { error: detail?.message ?? null });
  if (receipt.outcome === "accepted") tally.accepted += 1;
  else if (receipt.outcome === "rejected") tally.rejected += 1;
  else tally.conflicts += 1;
}

/** An operation whose answer was lost is never sent again before its receipt has been asked for. */
async function settleUncertain(
  deps: SyncDeps,
  session: SyncSession,
  tally: SyncResult,
): Promise<boolean> {
  const rows = await deps.db.all<OperationRow>(
    "select * from outbox_operation where state = 'uncertain' order by client_sequence",
  );
  for (const row of rows) {
    const reply = await call(session, `/v1/sync/operations/${encodeURIComponent(row.op_id)}`);
    if (reply === "offline") return false;
    if (reply.ok) await applyReceipt(deps, reply.body as Receipt, tally);
    else if (reply.status === 404) await move(deps.db, deps, row.op_id, "queued");
    else if (reply.status === 401) {
      tally.blocked = "auth";
      return false;
    }
  }
  return true;
}

async function upload(deps: SyncDeps, session: SyncSession, tally: SyncResult): Promise<void> {
  if (!(await settleUncertain(deps, session, tally))) return;
  for (;;) {
    const batch = await due(deps.db, deps.clock.now(), BATCH);
    if (batch.length === 0) return;
    for (const row of batch)
      await move(deps.db, deps, row.op_id, "transmitting", { attempt: true });
    const reply = await call(session, "/v1/sync/operations", {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify({
        operations: batch.map((row) => ({
          opId: row.op_id,
          kind: row.kind,
          institutionId: row.institution_id,
          resourceId: row.resource_id,
          baseVersion: row.base_version,
          clientSequence: row.client_sequence,
          dependsOn: JSON.parse(row.depends_on) as string[],
          payload: JSON.parse(row.payload) as unknown,
        })),
      }),
    });
    tally.uploaded += batch.length;
    if (reply === "offline" || (!reply.ok && reply.status >= 500)) {
      // The request may or may not have been applied: ask for receipts next time, never resend blind.
      for (const row of batch) {
        await move(deps.db, deps, row.op_id, "uncertain", { error: "No answer from the server." });
      }
      tally.uncertain += batch.length;
      tally.offline = reply === "offline";
      return;
    }
    if (!reply.ok) {
      // The server refused the batch as a whole (signed out, too large): nothing was applied.
      const retryAt = deps.clock.now() + backoff(batch[0]?.attempts ?? 1, 0.5);
      for (const row of batch) {
        await move(deps.db, deps, row.op_id, "queued", { error: problemCode(reply.body), retryAt });
      }
      if (reply.status === 401) tally.blocked = "auth";
      return;
    }
    const receipts = (reply.body as { receipts?: Receipt[] }).receipts ?? [];
    const byId = new Map(receipts.map((receipt) => [receipt.opId, receipt]));
    for (const row of batch) {
      const receipt = byId.get(row.op_id);
      if (receipt) await applyReceipt(deps, receipt, tally);
      else {
        await move(deps.db, deps, row.op_id, "uncertain", { error: "No receipt in the answer." });
        tally.uncertain += 1;
      }
    }
  }
}

interface Item {
  resourceType: string;
  resourceId: string;
  revision: number;
  payload: unknown;
}

async function store(deps: SyncDeps, view: string, items: readonly Item[]): Promise<void> {
  const now = deps.clock.now();
  await deps.db.transaction(async (tx) => {
    for (const item of items) {
      await tx.run(
        `insert into cache_record (view, resource_type, resource_id, revision, payload, updated_at)
         values (?, ?, ?, ?, ?, ?)
         on conflict (view, resource_type, resource_id) do update
            set revision = excluded.revision, payload = excluded.payload, updated_at = excluded.updated_at`,
        [
          view,
          item.resourceType,
          item.resourceId,
          item.revision,
          JSON.stringify(item.payload),
          now,
        ],
      );
      await tx.run(
        "delete from tombstone where view = ? and resource_type = ? and resource_id = ?",
        [view, item.resourceType, item.resourceId],
      );
    }
  });
}

async function setCursor(
  deps: SyncDeps,
  session: SyncSession,
  view: string,
  cursor: string,
): Promise<void> {
  await deps.db.run(
    `insert into sync_cursor (view, cursor, subject_id, workspace_id, updated_at) values (?, ?, ?, ?, ?)
     on conflict (view) do update set cursor = excluded.cursor, subject_id = excluded.subject_id,
        workspace_id = excluded.workspace_id, updated_at = excluded.updated_at`,
    [view, cursor, session.subjectId, session.workspaceId, deps.clock.now()],
  );
}

/** Reads a view from the start, keeps what it holds and removes what it no longer does. */
async function bootstrap(
  deps: SyncDeps,
  session: SyncSession,
  view: ViewName,
  tally: SyncResult,
): Promise<SyncResult["views"][string]> {
  const seen = new Set<string>();
  let token: string | null = null;
  for (;;) {
    const query = new URLSearchParams({ view });
    if (token) query.set("pageToken", token);
    const reply = await call(session, `/v1/sync/bootstrap?${query.toString()}`);
    if (reply === "offline") return "offline";
    if (!reply.ok) {
      if (reply.status === 401) tally.blocked = "auth";
      return "refused";
    }
    const page = reply.body as {
      items: Item[];
      hasMore: boolean;
      nextPageToken?: string;
      cursor?: string;
    };
    await store(deps, view, page.items);
    for (const item of page.items) seen.add(`${item.resourceType}\u0000${item.resourceId}`);
    if (page.hasMore && page.nextPageToken) {
      token = page.nextPageToken;
      continue;
    }
    // The snapshot is complete: whatever the device held that the snapshot does not contain is no
    // longer the device's to hold (a child a guardian lost, a notice that was withdrawn).
    const held = await deps.db.all<{ resource_type: string; resource_id: string }>(
      "select resource_type, resource_id from cache_record where view = ?",
      [view],
    );
    for (const row of held) {
      if (seen.has(`${row.resource_type}\u0000${row.resource_id}`)) continue;
      await purgeResource(
        deps.db,
        deps.clock,
        deps.files,
        view,
        row.resource_type,
        row.resource_id,
        "no longer held",
      );
      tally.purged += 1;
    }
    if (page.cursor) await setCursor(deps, session, view, page.cursor);
    return "bootstrapped";
  }
}

async function follow(
  deps: SyncDeps,
  session: SyncSession,
  view: ViewName,
  tally: SyncResult,
): Promise<SyncResult["views"][string]> {
  const row = await deps.db.first<{ cursor: string; subject_id: string; workspace_id: string }>(
    "select cursor, subject_id, workspace_id from sync_cursor where view = ?",
    [view],
  );
  // A cursor is bound to a person and an institution; one left by another person is never used.
  if (!row || row.subject_id !== session.subjectId || row.workspace_id !== session.workspaceId) {
    return bootstrap(deps, session, view, tally);
  }
  let cursor = row.cursor;
  let changed = false;
  for (;;) {
    const query = new URLSearchParams({ view, cursor });
    const reply = await call(session, `/v1/sync/changes?${query.toString()}`);
    if (reply === "offline") return "offline";
    if (!reply.ok) {
      if (problemCode(reply.body) === "cursor_invalid")
        return bootstrap(deps, session, view, tally);
      if (reply.status === 401) tally.blocked = "auth";
      return "refused";
    }
    const page = reply.body as {
      changes: {
        resourceType: string;
        resourceId: string;
        revision: number;
        change: string;
        payload: unknown;
      }[];
      hasMore: boolean;
      cursor: string;
    };
    for (const change of page.changes) {
      changed = true;
      if (change.change === "tombstone") {
        await purgeResource(
          deps.db,
          deps.clock,
          deps.files,
          view,
          change.resourceType,
          change.resourceId,
          "withdrawn",
        );
        tally.purged += 1;
      } else {
        await store(deps, view, [{ ...change, payload: change.payload ?? {} }]);
      }
    }
    cursor = page.cursor;
    await setCursor(deps, session, view, cursor);
    if (!page.hasMore) return changed ? "changed" : "unchanged";
  }
}

/** One synchronisation: upload what was queued, then bring the views up to date. */
export async function runSync(
  deps: SyncDeps,
  session: SyncSession,
  reason: string,
): Promise<SyncResult> {
  const tally: SyncResult = {
    reason,
    uploaded: 0,
    accepted: 0,
    rejected: 0,
    conflicts: 0,
    uncertain: 0,
    views: {},
    purged: 0,
    offline: false,
  };
  await upload(deps, session, tally);
  if (tally.blocked || tally.offline) return tally;
  for (const view of session.views ?? VIEWS) {
    const outcome = await follow(deps, session, view, tally);
    tally.views[view] = outcome;
    if (outcome === "offline") {
      tally.offline = true;
      break;
    }
    if (tally.blocked) break;
  }
  if (!tally.offline && !tally.blocked) {
    await deps.db.run("update session_metadata set last_synced_at = ? where id = 1", [
      deps.clock.now(),
    ]);
  }
  return tally;
}
