/* The only module that touches expo-sqlite, expo-secure-store, expo-crypto and expo-file-system.
   Everything else in the data layer sees the interfaces in ../ports. */
import * as Crypto from "expo-crypto";
import { Directory, File, Paths } from "expo-file-system";
import * as SecureStore from "expo-secure-store";
import * as SQLite from "expo-sqlite";

import type { Crypto as CryptoPort, Db, DbFactory, Files, KeyStore, Param } from "../ports";

type Handle = Pick<
  SQLite.SQLiteDatabase,
  "execAsync" | "runAsync" | "getFirstAsync" | "getAllAsync"
>;

class NativeDb implements Db {
  constructor(
    private readonly handle: Handle,
    private readonly database: SQLite.SQLiteDatabase,
    private readonly nested = false,
  ) {}

  exec(sql: string): Promise<void> {
    return this.handle.execAsync(sql);
  }

  async run(sql: string, params: readonly Param[] = []): Promise<{ changes: number }> {
    const result = await this.handle.runAsync(sql, [...params]);
    return { changes: result.changes };
  }

  first<T>(sql: string, params: readonly Param[] = []): Promise<T | null> {
    return this.handle.getFirstAsync<T>(sql, [...params]);
  }

  all<T>(sql: string, params: readonly Param[] = []): Promise<T[]> {
    return this.handle.getAllAsync<T>(sql, [...params]);
  }

  async transaction<T>(work: (tx: Db) => Promise<T>): Promise<T> {
    if (this.nested) return work(this);
    let result: T | undefined;
    await this.database.withExclusiveTransactionAsync(async (txn) => {
      result = await work(new NativeDb(txn, this.database, true));
    });
    return result as T;
  }

  close(): Promise<void> {
    return this.database.closeAsync();
  }
}

export const nativeFactory: DbFactory = {
  async open(name) {
    const database = await SQLite.openDatabaseAsync(name);
    return new NativeDb(database, database);
  },
  destroy: (name) => SQLite.deleteDatabaseAsync(name),
};

const KEY = "slatepencil.db.key";
const STAGED = "slatepencil.db.key.staged";
const protectedByDevice = {
  keychainAccessible: SecureStore.WHEN_UNLOCKED_THIS_DEVICE_ONLY,
} satisfies SecureStore.SecureStoreOptions;

export const secureKeyStore: KeyStore = {
  read: () => SecureStore.getItemAsync(KEY, protectedByDevice),
  write: (key) => SecureStore.setItemAsync(KEY, key, protectedByDevice),
  readStaged: () => SecureStore.getItemAsync(STAGED, protectedByDevice),
  stage: (key) => SecureStore.setItemAsync(STAGED, key, protectedByDevice),
  async promote() {
    const staged = await SecureStore.getItemAsync(STAGED, protectedByDevice);
    if (!staged) return;
    await SecureStore.setItemAsync(KEY, staged, protectedByDevice);
    await SecureStore.deleteItemAsync(STAGED, protectedByDevice);
  },
  async clear() {
    await SecureStore.deleteItemAsync(KEY, protectedByDevice);
    await SecureStore.deleteItemAsync(STAGED, protectedByDevice);
  },
};

export const nativeCrypto: CryptoPort = {
  randomBytes: (count) => Crypto.getRandomBytesAsync(count),
  sha256: (text) =>
    Crypto.digestStringAsync(Crypto.CryptoDigestAlgorithm.SHA256, text, {
      encoding: Crypto.CryptoEncoding.HEX,
    }),
  randomId: () => Crypto.randomUUID(),
};

/** Files that wait for upload live here; the directory is removed whole at sign-out. */
const attachmentDirectory = (): Directory => new Directory(Paths.document, "attachments");

export const nativeFiles: Files = {
  async remove(path) {
    const file = new File(path);
    if (file.exists) file.delete();
  },
  async removeAll() {
    const directory = attachmentDirectory();
    if (directory.exists) directory.delete();
  },
};
