-- Row-level security for the tables the downloads of an institution's records write that no other
-- part covers. Same form as ../enable.sql; applied with it at cut-over.
-- Each statement can be run twice: the policy is dropped before it is made.
--
-- `data_import` is covered by bulk.sql and `security_event` by bulk.sql and staff.sql.

ALTER TABLE "public"."data_export" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."data_export";
CREATE POLICY "tenant_isolation" ON "public"."data_export"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

ALTER TABLE "public"."data_restore_check" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."data_restore_check";
CREATE POLICY "tenant_isolation" ON "public"."data_restore_check"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));
