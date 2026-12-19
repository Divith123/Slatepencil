-- Row-level security for the homework tables: the second defence behind the application's own
-- workspace checks. Same form and same contract as ../enable.sql; applied by the operator at cut-over.

ALTER TABLE "public"."homework_assignment" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."homework_assignment";
CREATE POLICY "tenant_isolation" ON "public"."homework_assignment"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

ALTER TABLE "public"."homework_submission" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."homework_submission";
CREATE POLICY "tenant_isolation" ON "public"."homework_submission"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

