import { describe, expect, test } from "vitest";

import { DATABASE_NAME, openEncrypted, rotateKey, type OpenDeps } from "./open";
import { EncryptionUnavailableError } from "../errors";
import { fakeCrypto, FakeFactory, FakeKeys, TestClock } from "../testing/fakes";

function setup(cipher: boolean) {
  const factory = new FakeFactory({ cipher });
  const keys = new FakeKeys();
  const deps: OpenDeps = { factory, keys, crypto: fakeCrypto, clock: new TestClock() };
  return { factory, keys, deps };
}

describe("opening the encrypted database", () => {
  test("generates a 256-bit key, stores it and opens", async () => {
    const { deps, keys, factory } = setup(true);
    const db = await openEncrypted(deps);
    expect(keys.current).toMatch(/^[0-9a-f]{64}$/);
    expect(factory.tables(DATABASE_NAME)).toContain("outbox_operation");
    await db.close();
  });

  test("fails closed when the build has no SQLCipher, and creates nothing", async () => {
    const { deps, factory } = setup(false);
    await expect(openEncrypted(deps)).rejects.toBeInstanceOf(EncryptionUnavailableError);
    expect(factory.tables(DATABASE_NAME)).toEqual([]);
  });

  test("reopens with the same key and keeps the data", async () => {
    const { deps } = setup(true);
    const first = await openEncrypted(deps);
    await first.run(
      "insert into sync_cursor (view, cursor, subject_id, workspace_id, updated_at) values ('v','c','s','w',1)",
    );
    const second = await openEncrypted(deps);
    expect(await second.all("select * from sync_cursor")).toHaveLength(1);
  });

  test("a key that does not open the file is an error, not a fresh empty database", async () => {
    const { deps, keys } = setup(true);
    await openEncrypted(deps);
    keys.current = "0".repeat(64);
    await expect(openEncrypted(deps)).rejects.toBeInstanceOf(EncryptionUnavailableError);
  });

  test("a rekey cut short between staging and promoting still opens", async () => {
    const { deps, keys } = setup(true);
    const db = await openEncrypted(deps);
    const old = keys.current;
    // The crash: the new key was staged and the file re-keyed, but never promoted.
    const next = "ab".repeat(32);
    await keys.stage(next);
    await db.exec(`pragma rekey = "x'${next}'"`);
    const reopened = await openEncrypted(deps);
    expect(keys.current).toBe(next);
    expect(keys.staged).toBeNull();
    expect(old).not.toBe(next);
    await reopened.close();
  });

  test("rotating the key promotes it and the file opens under it", async () => {
    const { deps, keys } = setup(true);
    const db = await openEncrypted(deps);
    const old = keys.current;
    await rotateKey(db, deps);
    expect(keys.current).not.toBe(old);
    await openEncrypted(deps);
  });
});
