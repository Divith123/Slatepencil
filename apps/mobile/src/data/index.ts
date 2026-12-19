import { nativeCrypto, nativeFactory, nativeFiles, secureKeyStore } from "./db/native";
import { createDataLayer } from "./layer";

export { EncryptionUnavailableError } from "./errors";
export type { CachedRecord } from "./layer";
export type { NewOperation, OperationView } from "./outbox/outbox";
export type { OperationState } from "./outbox/states";
export { isOfflineAllowed, VIEWS, type ViewName } from "./policy";
export type { SyncResult, SyncSession } from "./sync/engine";

const layer = createDataLayer({
  factory: nativeFactory,
  keys: secureKeyStore,
  crypto: nativeCrypto,
  files: nativeFiles,
  clock: { now: () => Date.now() },
});

export const openEncryptedDatabase = layer.openEncryptedDatabase;
export const closeDatabase = layer.closeDatabase;
export const purgeAllLocalData = layer.purgeAllLocalData;
export const isDatabaseOpen = layer.isDatabaseOpen;
export const setSyncSession = layer.setSyncSession;
export const observeOperations = layer.observeOperations;
export const readCached = layer.readCached;
export const lastSyncedAt = layer.lastSyncedAt;

export type SyncReason = "foreground" | "manual" | "push" | "background";
export const syncNow = (reason: SyncReason) => layer.syncNow(reason);

/** Records an intent in the encrypted queue; the id is the operation's id on the server. */
export const enqueueOperation = layer.enqueueOperation;
