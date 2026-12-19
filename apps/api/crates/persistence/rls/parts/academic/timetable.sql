-- Row-level security for the timetable tables: the second defence behind the application's own
-- workspace checks. Same form and same contract as ../enable.sql; applied by the operator at cut-over.

ALTER TABLE "public"."period" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."period";
CREATE POLICY "tenant_isolation" ON "public"."period"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

ALTER TABLE "public"."subject" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."subject";
CREATE POLICY "tenant_isolation" ON "public"."subject"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

ALTER TABLE "public"."timetable_entry" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."timetable_entry";
CREATE POLICY "tenant_isolation" ON "public"."timetable_entry"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

ALTER TABLE "public"."timetable_cover" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."timetable_cover";
CREATE POLICY "tenant_isolation" ON "public"."timetable_cover"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

