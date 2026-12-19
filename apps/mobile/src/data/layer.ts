import { sweepOrphans } from "./attachments";
import { openEncrypted, type OpenDeps } from "./db/open";
import { EncryptionUnavailableError } from "./errors";
import { enqueue, list, type NewOperation, type OperationView } from "./outbox/outbox";
import type { Clock, Crypto, Db, DbFactory, Files, KeyStore } from "./ports";
import { runSync, type SyncResult, type SyncSession } from "./sync/engine";
import { purgeResource } from "./sync/purge";

/** The version of the native capabilities this build understands; sent with the session so the server
 *  and the JS never assume a native API the installed binary lacks. */
const CAPABILITY_VERSION = 1;

export interface CachedRecord<T = unknown> {
  view: string;
  resourceType: string;
  resourceId: string;
  revision: number;
  payload: T;
}

export interface LayerDeps {
  factory: DbFactory;
  keys: KeyStore;
  crypto: Crypto;
  files: Files;
  clock: Clock;
}

/**
 * The data layer as the app uses it: one encrypted database, one sync session, one queue of
 * intents. Built from its device ports, so the same code runs under test with a fake database.
 */
export function createDataLayer(deps: LayerDeps) {
  let db: Db | null = null;
  let session: SyncSession | null = null;
  let running: Promise<SyncResult> | null = null;
  const listeners = new Set<(operations: OperationView[]) => void>();

  const open = (): Db => {
    if (!db) throw new EncryptionUnavailableError("The local database is not open.");
    return db;
  };

  const emit = async (): Promise<void> => {
    if (!db || listeners.size === 0) return;
    const operations = await list(db);
    for (const listener of listeners) listener(operations);
  };

  const openDeps = (): OpenDeps => ({
    factory: deps.factory,
    keys: deps.keys,
    crypto: deps.crypto,
    clock: deps.clock,
  });

  /** Everything the device holds for someone else is removed when a different person or institution
   *  signs in: cached records, cursors, and operations they had not sent. */
  async function clearForNewSubject(handle: Db): Promise<void> {
    const views = await handle.all<{ view: string; resource_type: string; resource_id: string }>(
      "select view, resource_type, resource_id from cache_record",
    );
    for (const row of views) {
      await purgeResource(
        handle,
        deps.clock,
        deps.files,
        row.view,
        row.resource_type,
        row.resource_id,
        "another person signed in",
      );
    }
    await handle.transaction(async (tx) => {
      await tx.run("delete from sync_cursor");
      await tx.run(
        "delete from outbox_operation where state in ('draft','queued','transmitting','uncertain')",
      );
      await tx.run("delete from attachment_pending");
    });
  }

  return {
    /** Opens, keys and migrates the database, or throws EncryptionUnavailableError. */
    async openEncryptedDatabase(): Promise<void> {
      if (db) return;
      db = await openEncrypted(openDeps());
      // Files that nothing waits for any more are removed as soon as the database is readable.
      await sweepOrphans(db, deps.files).catch(() => 0);
    },

    async closeDatabase(): Promise<void> {
      session = null;
      const handle = db;
      db = null;
      await handle?.close();
    },

    /** Closes the database and removes the file, its key, and every file waiting to be sent. */
    async purgeAllLocalData(): Promise<void> {
      session = null;
      const handle = db;
      db = null;
      await handle?.close().catch(() => undefined);
      await deps.factory.destroy("slatepencil-private.db").catch(() => undefined);
      await deps.keys.clear();
      await deps.files.removeAll();
      listeners.forEach((listener) => listener([]));
    },

    isDatabaseOpen: (): boolean => db !== null,

    async setSyncSession(next: SyncSession | null): Promise<void> {
      session = next;
      if (!next || !db) return;
      const stored = await db.first<{ subject_id: string; workspace_id: string }>(
        "select subject_id, workspace_id from session_metadata where id = 1",
      );
      if (
        stored &&
        (stored.subject_id !== next.subjectId || stored.workspace_id !== next.workspaceId)
      ) {
        await clearForNewSubject(db);
      }
      await db.run(
        `insert into session_metadata (id, subject_id, workspace_id, capability_version, updated_at)
         values (1, ?, ?, ?, ?)
         on conflict (id) do update set subject_id = excluded.subject_id, workspace_id = excluded.workspace_id,
            capability_version = excluded.capability_version, updated_at = excluded.updated_at`,
        [
          next.subjectId,
          next.workspaceId,
          next.capabilityVersion ?? CAPABILITY_VERSION,
          deps.clock.now(),
        ],
      );
    },

    /** Runs one synchronisation; a second call while one runs joins it. */
    syncNow(reason: string): Promise<SyncResult> {
      if (running) return running;
      const handle = open();
      const current = session;
      if (!current) {
        return Promise.resolve({
          reason,
          uploaded: 0,
          accepted: 0,
          rejected: 0,
          conflicts: 0,
          uncertain: 0,
          views: {},
          purged: 0,
          blocked: "auth",
          offline: false,
        });
      }
      running = runSync(
        { db: handle, crypto: deps.crypto, clock: deps.clock, files: deps.files },
        current,
        reason,
      ).finally(async () => {
        running = null;
        await emit();
      });
      return running;
    },

    async enqueueOperation(input: NewOperation): Promise<string> {
      const id = await enqueue(open(), deps, input);
      await emit();
      return id;
    },

    observeOperations(listener: (operations: OperationView[]) => void): () => void {
      listeners.add(listener);
      void emit();
      return () => listeners.delete(listener);
    },

    async readCached<T = unknown>(
      resourceType: string,
      scope?: string,
    ): Promise<CachedRecord<T>[]> {
      const handle = open();
      const rows = await handle.all<{
        view: string;
        resource_type: string;
        resource_id: string;
        revision: number;
        payload: string;
      }>(
        scope
          ? "select view, resource_type, resource_id, revision, payload from cache_record where resource_type = ? and view = ? order by resource_id"
          : "select view, resource_type, resource_id, revision, payload from cache_record where resource_type = ? order by resource_id",
        scope ? [resourceType, scope] : [resourceType],
      );
      return rows.map((row) => ({
        view: row.view,
        resourceType: row.resource_type,
        resourceId: row.resource_id,
        revision: row.revision,
        payload: JSON.parse(row.payload) as T,
      }));
    },

    /** When the last complete synchronisation finished, for "last synced" on screen. */
    async lastSyncedAt(): Promise<number | null> {
      const row = await open().first<{ last_synced_at: number | null }>(
        "select last_synced_at from session_metadata where id = 1",
      );
      return row?.last_synced_at ?? null;
    },
  };
}

export type DataLayer = ReturnType<typeof createDataLayer>;
