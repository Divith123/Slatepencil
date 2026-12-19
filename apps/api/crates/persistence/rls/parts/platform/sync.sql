-- Row-level security for the offline-sync tables. Same form as ../enable.sql; applied with it.
-- Each statement can be run twice: the policy is dropped before it is made.

ALTER TABLE "public"."sync_change" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."sync_change";
CREATE POLICY "tenant_isolation" ON "public"."sync_change"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

ALTER TABLE "public"."operation_receipt" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."operation_receipt";
CREATE POLICY "tenant_isolation" ON "public"."operation_receipt"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

ALTER TABLE "public"."push_token" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."push_token";
CREATE POLICY "tenant_isolation" ON "public"."push_token"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));
