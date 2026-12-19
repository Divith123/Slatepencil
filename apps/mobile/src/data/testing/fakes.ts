/* Test doubles for the device ports. The database is node:sqlite standing in for SQLCipher: a key is
   remembered per file and a wrong one makes the first read fail, as the real thing does. */
import { createHash, randomBytes } from "node:crypto";
import { DatabaseSync } from "node:sqlite";

import type { Clock, Crypto, Db, DbFactory, Files, KeyStore, Param } from "../ports";

class SqliteDb implements Db {
  constructor(
    private readonly sqlite: DatabaseSync,
    private readonly file: { key: string | null },
    private readonly options: { cipher: boolean },
    private session: { key: string | null } = { key: null },
    private depth = { level: 0 },
  ) {}

  private locked(): boolean {
    return this.options.cipher && this.file.key !== null && this.session.key !== this.file.key;
  }

  async exec(sql: string): Promise<void> {
    const key = /^pragma (re)?key = "x'([0-9a-f]+)'"$/i.exec(sql.trim());
    if (key) {
      if (this.options.cipher) {
        if (key[1]) this.file.key = key[2] ?? null;
        else if (this.file.key === null) this.file.key = key[2] ?? null;
        this.session.key = key[2] ?? null;
      }
      return;
    }
    this.sqlite.exec(sql);
  }

  async run(sql: string, params: readonly Param[] = []): Promise<{ changes: number }> {
    const result = this.sqlite.prepare(sql).run(...params);
    return { changes: Number(result.changes) };
  }

  async first<T>(sql: string, params: readonly Param[] = []): Promise<T | null> {
    if (/^\s*pragma cipher_version/i.test(sql)) {
      return (this.options.cipher ? { cipher_version: "4.6.1 community" } : null) as T | null;
    }
    if (this.locked()) throw new Error("file is not a database");
    return (this.sqlite.prepare(sql).get(...params) as T | undefined) ?? null;
  }

  async all<T>(sql: string, params: readonly Param[] = []): Promise<T[]> {
    if (this.locked()) throw new Error("file is not a database");
    return this.sqlite.prepare(sql).all(...params) as T[];
  }

  async transaction<T>(work: (tx: Db) => Promise<T>): Promise<T> {
    if (this.depth.level > 0) return work(this);
    this.sqlite.exec("begin");
    this.depth.level = 1;
    try {
      const result = await work(this);
      this.sqlite.exec("commit");
      return result;
    } catch (error) {
      this.sqlite.exec("rollback");
      throw error;
    } finally {
      this.depth.level = 0;
    }
  }

  async close(): Promise<void> {
    /* The file outlives the connection, as a file does. */
  }
}

export class FakeFactory implements DbFactory {
  readonly files = new Map<string, { sqlite: DatabaseSync; file: { key: string | null } }>();
  opened = 0;

  constructor(private readonly options: { cipher: boolean } = { cipher: true }) {}

  async open(name: string): Promise<Db> {
    let entry = this.files.get(name);
    if (!entry) {
      entry = { sqlite: new DatabaseSync(":memory:"), file: { key: null } };
      this.files.set(name, entry);
    }
    this.opened += 1;
    return new SqliteDb(entry.sqlite, entry.file, this.options);
  }

  async destroy(name: string): Promise<void> {
    this.files.delete(name);
  }

  /** The tables the file holds, read without any key: what someone with the file would see. */
  tables(name: string): string[] {
    const entry = this.files.get(name);
    return entry
      ? (
          entry.sqlite.prepare("select name from sqlite_master where type = 'table'").all() as {
            name: string;
          }[]
        ).map((r) => r.name)
      : [];
  }
}

export class FakeKeys implements KeyStore {
  current: string | null = null;
  staged: string | null = null;
  async read() {
    return this.current;
  }
  async write(key: string) {
    this.current = key;
  }
  async readStaged() {
    return this.staged;
  }
  async stage(key: string) {
    this.staged = key;
  }
  async promote() {
    if (this.staged) {
      this.current = this.staged;
      this.staged = null;
    }
  }
  async clear() {
    this.current = null;
    this.staged = null;
  }
}

export class FakeFiles implements Files {
  removed: string[] = [];
  all = false;
  async remove(path: string) {
    this.removed.push(path);
  }
  async removeAll() {
    this.all = true;
  }
}

let counter = 0;
export const fakeCrypto: Crypto = {
  async randomBytes(count) {
    return new Uint8Array(randomBytes(count));
  },
  async sha256(text) {
    return createHash("sha256").update(text).digest("hex");
  },
  randomId() {
    counter += 1;
    return `op-${String(counter).padStart(8, "0")}`;
  },
};

export class TestClock implements Clock {
  constructor(public time = 1_000_000) {}
  now() {
    return this.time;
  }
  advance(ms: number) {
    this.time += ms;
  }
}

/** A Response with a JSON body, as the API answers. */
export const reply = (status: number, body: unknown): Response =>
  new Response(JSON.stringify(body), { status, headers: { "content-type": "application/json" } });
