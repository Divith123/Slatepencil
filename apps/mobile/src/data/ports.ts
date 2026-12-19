/* What the data layer needs from the device, as small interfaces. The native adapters (expo-sqlite,
   expo-secure-store, expo-crypto, expo-file-system) implement them in one place each, so everything
   else is plain TypeScript that runs, and is tested, without a phone. */

export type Param = string | number | null;

/** One SQL connection. `transaction` runs `work` atomically: it commits when it returns and rolls
 *  back when it throws. */
export interface Db {
  exec(sql: string): Promise<void>;
  run(sql: string, params?: readonly Param[]): Promise<{ changes: number }>;
  first<T>(sql: string, params?: readonly Param[]): Promise<T | null>;
  all<T>(sql: string, params?: readonly Param[]): Promise<T[]>;
  transaction<T>(work: (tx: Db) => Promise<T>): Promise<T>;
  close(): Promise<void>;
}

/** The OS-protected place the database key lives. */
export interface KeyStore {
  read(): Promise<string | null>;
  write(key: string): Promise<void>;
  /** A replacement key being rolled in: the file may already be under it if a rekey was cut short. */
  readStaged(): Promise<string | null>;
  stage(key: string): Promise<void>;
  /** Makes the staged key the key. */
  promote(): Promise<void>;
  clear(): Promise<void>;
}

export interface Crypto {
  /** Cryptographically random bytes. */
  randomBytes(count: number): Promise<Uint8Array>;
  /** Lower-case hex SHA-256 of UTF-8 text. */
  sha256(text: string): Promise<string>;
  randomId(): string;
}

/** The app-private directory attachments wait in. */
export interface Files {
  remove(path: string): Promise<void>;
  removeAll(): Promise<void>;
}

export interface Clock {
  now(): number;
}

/** What the data layer opens a database through. */
export interface DbFactory {
  open(name: string): Promise<Db>;
  destroy(name: string): Promise<void>;
}
