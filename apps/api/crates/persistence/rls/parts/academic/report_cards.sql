-- Row-level security for report cards: the second defence behind the application's own workspace
-- checks. Same form and same contract as ../enable.sql; applied by the operator at cut-over.

ALTER TABLE "public"."report_remark" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."report_remark";
CREATE POLICY "tenant_isolation" ON "public"."report_remark"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

ALTER TABLE "public"."report_release" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."report_release";
CREATE POLICY "tenant_isolation" ON "public"."report_release"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));
