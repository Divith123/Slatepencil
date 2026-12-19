import { SchemaMismatchError } from "../errors";
import type { Crypto, Db } from "../ports";

/* The local schema, as versioned migrations. A migration is never edited once shipped: its checksum
   is stored when it is applied, and a database whose stored checksum differs, or that is ahead of
   this build, is refused instead of altered. */

export interface Migration {
  version: number;
  name: string;
  sql: string;
}

export const MIGRATIONS: readonly Migration[] = [
  {
    version: 1,
    name: "initial",
    sql: `
create table session_metadata (
  id integer primary key check (id = 1),
  subject_id text not null,
  workspace_id text not null,
  capability_version integer not null,
  authority text,
  last_synced_at integer,
  updated_at integer not null
);
create table cache_record (
  view text not null,
  resource_type text not null,
  resource_id text not null,
  revision integer not null,
  classification text not null default 'restricted',
  payload text not null,
  updated_at integer not null,
  primary key (view, resource_type, resource_id)
);
create table sync_cursor (
  view text primary key,
  cursor text not null,
  subject_id text not null,
  workspace_id text not null,
  updated_at integer not null
);
create table outbox_operation (
  op_id text primary key,
  kind text not null,
  institution_id text not null,
  resource_id text not null,
  base_version integer,
  client_sequence integer not null unique,
  depends_on text not null default '[]',
  payload text not null,
  payload_hash text not null,
  state text not null check (state in ('draft','queued','transmitting','accepted','rejected','conflict','uncertain')),
  attempts integer not null default 0,
  next_attempt_at integer,
  last_error text,
  created_at integer not null,
  updated_at integer not null
);
create index outbox_state_idx on outbox_operation (state, client_sequence);
create table operation_receipt (
  op_id text primary key,
  outcome text not null check (outcome in ('accepted','rejected','conflict')),
  detail text not null,
  server_revision integer,
  received_at integer not null
);
create table tombstone (
  view text not null,
  resource_type text not null,
  resource_id text not null,
  reason text not null,
  purged_at integer not null,
  primary key (view, resource_type, resource_id)
);
create table attachment_pending (
  id text primary key,
  op_id text,
  file_ref text not null,
  sha256 text not null,
  bytes integer not null,
  state text not null check (state in ('pending','uploading','uploaded','failed')),
  uploaded_bytes integer not null default 0,
  created_at integer not null
);
`,
  },
];

/** Applies every migration this database has not seen, each in one transaction with its record. */
export async function migrate(
  db: Db,
  crypto: Crypto,
  now: number,
  migrations: readonly Migration[] = MIGRATIONS,
): Promise<void> {
  await db.exec(
    "create table if not exists local_schema (version integer primary key, name text not null, checksum text not null, applied_at integer not null)",
  );
  const applied = await db.all<{ version: number; checksum: string }>(
    "select version, checksum from local_schema order by version",
  );
  const known = new Map(migrations.map((migration) => [migration.version, migration]));
  for (const row of applied) {
    const migration = known.get(row.version);
    if (!migration) {
      throw new SchemaMismatchError(
        `This database is at schema ${row.version}, which this build does not know.`,
      );
    }
    if ((await crypto.sha256(migration.sql)) !== row.checksum) {
      throw new SchemaMismatchError(`Schema ${row.version} was changed after it shipped.`);
    }
  }
  const have = new Set(applied.map((row) => row.version));
  for (const migration of migrations) {
    if (have.has(migration.version)) continue;
    const checksum = await crypto.sha256(migration.sql);
    await db.transaction(async (tx) => {
      await tx.exec(migration.sql);
      await tx.run(
        "insert into local_schema (version, name, checksum, applied_at) values (?, ?, ?, ?)",
        [migration.version, migration.name, checksum, now],
      );
    });
  }
}
