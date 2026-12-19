import { describe, expect, test } from "vitest";

import { SchemaMismatchError } from "../errors";
import { migrate, MIGRATIONS } from "./schema";
import { fakeCrypto, FakeFactory } from "../testing/fakes";

const TABLES = [
  "session_metadata",
  "cache_record",
  "sync_cursor",
  "outbox_operation",
  "operation_receipt",
  "tombstone",
  "attachment_pending",
  "local_schema",
];

async function fresh() {
  const factory = new FakeFactory({ cipher: false });
  return { db: await factory.open("x"), factory };
}

describe("the local schema", () => {
  test("creates the eight tables once and is safe to run again", async () => {
    const { db, factory } = await fresh();
    await migrate(db, fakeCrypto, 1);
    await migrate(db, fakeCrypto, 2);
    expect(factory.tables("x").toSorted()).toEqual(expect.arrayContaining(TABLES));
    const rows = await db.all<{ version: number }>("select version from local_schema");
    expect(rows).toHaveLength(1);
  });

  test("refuses a migration that was edited after it shipped", async () => {
    const { db } = await fresh();
    await migrate(db, fakeCrypto, 1);
    const edited = [{ ...MIGRATIONS[0]!, sql: `${MIGRATIONS[0]!.sql}\n-- changed` }];
    await expect(migrate(db, fakeCrypto, 2, edited)).rejects.toBeInstanceOf(SchemaMismatchError);
  });

  test("refuses a database from a newer build and drops nothing", async () => {
    const { db } = await fresh();
    await migrate(db, fakeCrypto, 1);
    await db.run(
      "insert into local_schema (version, name, checksum, applied_at) values (99, 'future', 'x', 1)",
    );
    await db.run(
      "insert into cache_record (view, resource_type, resource_id, revision, payload, updated_at) values ('v','t','1',1,'{}',1)",
    );
    await expect(migrate(db, fakeCrypto, 2)).rejects.toBeInstanceOf(SchemaMismatchError);
    expect((await db.all("select * from cache_record")).length).toBe(1);
  });

  test("a failing migration leaves no half-applied schema", async () => {
    const { db, factory } = await fresh();
    const broken = [
      {
        version: 1,
        name: "broken",
        sql: "create table a (x integer); create table a (y integer);",
      },
    ];
    await expect(migrate(db, fakeCrypto, 1, broken)).rejects.toThrow();
    expect(factory.tables("x")).not.toContain("a");
    expect(await db.all("select * from local_schema")).toHaveLength(0);
  });
});
