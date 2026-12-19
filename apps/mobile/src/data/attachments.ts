import type { Db, Files } from "./ports";

/* A file waiting to be sent has a row in `attachment_pending` (what it is, how far it got). Bytes sit in
   the app-private directory under the OS's own file protection: SQLCipher covers the database, not these
   files. Nothing is sent as "uploaded" before the server has said so. */

interface AttachmentRow {
  id: string;
  file_ref: string;
}

/** Temporary files nothing waits for any more: their operation is gone. */
export async function sweepOrphans(db: Db, files: Files): Promise<number> {
  const rows = await db.all<AttachmentRow>(
    "select id, file_ref from attachment_pending where op_id is not null and op_id not in (select op_id from outbox_operation)",
  );
  for (const row of rows) {
    await db.run("delete from attachment_pending where id = ?", [row.id]);
    await files.remove(row.file_ref).catch(() => undefined);
  }
  return rows.length;
}
