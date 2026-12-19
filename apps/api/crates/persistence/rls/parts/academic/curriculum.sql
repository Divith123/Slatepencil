-- Row-level security for the curriculum tables: the second defence behind the application's own
-- workspace checks. Same form and same contract as ../enable.sql; applied by the operator at cut-over.

ALTER TABLE "public"."syllabus" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."syllabus";
CREATE POLICY "tenant_isolation" ON "public"."syllabus"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

ALTER TABLE "public"."syllabus_version" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."syllabus_version";
CREATE POLICY "tenant_isolation" ON "public"."syllabus_version"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

ALTER TABLE "public"."syllabus_topic" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."syllabus_topic";
CREATE POLICY "tenant_isolation" ON "public"."syllabus_topic"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

ALTER TABLE "public"."syllabus_coverage" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."syllabus_coverage";
CREATE POLICY "tenant_isolation" ON "public"."syllabus_coverage"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

