import type { Clock, Db, Files } from "../ports";

/** Removes a record from the device and writes down that it was removed. Everything derived from it
 *  goes too: the operations still waiting that were about it, and their files. */
export async function purgeResource(
  db: Db,
  clock: Clock,
  files: Files | undefined,
  view: string,
  resourceType: string,
  resourceId: string,
  reason: string,
): Promise<void> {
  const pending = await db.all<{ file_ref: string }>(
    `select a.file_ref from attachment_pending a join outbox_operation o on o.op_id = a.op_id
      where o.resource_id = ? and o.state in ('draft','queued')`,
    [resourceId],
  );
  await db.transaction(async (tx) => {
    await tx.run(
      "delete from cache_record where view = ? and resource_type = ? and resource_id = ?",
      [view, resourceType, resourceId],
    );
    await tx.run(
      `delete from attachment_pending where op_id in
         (select op_id from outbox_operation where resource_id = ? and state in ('draft','queued'))`,
      [resourceId],
    );
    await tx.run(
      "delete from outbox_operation where resource_id = ? and state in ('draft','queued')",
      [resourceId],
    );
    await tx.run(
      `insert into tombstone (view, resource_type, resource_id, reason, purged_at) values (?, ?, ?, ?, ?)
       on conflict (view, resource_type, resource_id) do update set reason = excluded.reason, purged_at = excluded.purged_at`,
      [view, resourceType, resourceId, reason, clock.now()],
    );
  });
  for (const { file_ref } of pending) await files?.remove(file_ref).catch(() => undefined);
}
