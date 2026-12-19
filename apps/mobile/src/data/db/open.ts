import { EncryptionUnavailableError } from "../errors";
import type { Clock, Crypto, Db, DbFactory, KeyStore } from "../ports";
import { migrate } from "./schema";

export const DATABASE_NAME = "slatepencil-private.db";

export interface OpenDeps {
  factory: DbFactory;
  keys: KeyStore;
  crypto: Crypto;
  clock: Clock;
}

const hex = (bytes: Uint8Array): string =>
  Array.from(bytes, (byte) => byte.toString(16).padStart(2, "0")).join("");

/** The SQLCipher raw-key form. The key is hex that this module generated, never user text. */
const rawKey = (key: string): string => `x'${key}'`;

async function keysToTry(deps: OpenDeps): Promise<string[]> {
  const current = await deps.keys.read();
  if (current && /^[0-9a-f]{64}$/.test(current)) {
    const staged = await deps.keys.readStaged();
    return staged && /^[0-9a-f]{64}$/.test(staged) ? [current, staged] : [current];
  }
  const fresh = hex(await deps.crypto.randomBytes(32));
  await deps.keys.write(fresh);
  return [fresh];
}

/** Keys the file in `db`, and says whether it opened. */
async function unlock(db: Db, key: string): Promise<boolean> {
  await db.exec(`pragma key = "${rawKey(key)}"`);
  const cipher = await db.first<{ cipher_version?: string }>("pragma cipher_version");
  if (!cipher?.cipher_version) throw new EncryptionUnavailableError();
  try {
    // Reads the first page: this throws when the key does not match the file.
    await db.first("select count(*) as tables from sqlite_master");
    return true;
  } catch {
    return false;
  }
}

/**
 * Opens the encrypted database and fails closed. `PRAGMA key` is silently ignored by a build without
 * SQLCipher, which would leave the file in plain text, so `PRAGMA cipher_version` must return a row
 * before anything is read or created. A key that does not open the file is an error, never a reason
 * to start an empty one over it. A staged key is tried after the current one, for a rekey that was
 * cut short.
 */
export async function openEncrypted(deps: OpenDeps): Promise<Db> {
  const keys = await keysToTry(deps);
  for (const [index, key] of keys.entries()) {
    const db = await deps.factory.open(DATABASE_NAME);
    try {
      if (!(await unlock(db, key))) {
        await db.close().catch(() => undefined);
        continue;
      }
      if (index > 0) await deps.keys.promote();
      await migrate(db, deps.crypto, deps.clock.now());
      return db;
    } catch (error) {
      await db.close().catch(() => undefined);
      throw error;
    }
  }
  throw new EncryptionUnavailableError("The stored key does not open the local database.");
}

/** Re-encrypts the file under a new key. The new key is staged first and promoted after, so a crash
 *  between the two leaves a file that one of the two stored keys opens. */
export async function rotateKey(db: Db, deps: OpenDeps): Promise<void> {
  const next = hex(await deps.crypto.randomBytes(32));
  await deps.keys.stage(next);
  await db.exec(`pragma rekey = "${rawKey(next)}"`);
  await deps.keys.promote();
}
