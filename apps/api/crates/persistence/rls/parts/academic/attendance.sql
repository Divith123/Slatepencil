-- Row-level security for the attendance tables: the second defence behind the application's own
-- workspace checks. Same form and same contract as ../enable.sql; applied by the operator at cut-over.

ALTER TABLE "public"."attendance_register" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."attendance_register";
CREATE POLICY "tenant_isolation" ON "public"."attendance_register"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

ALTER TABLE "public"."attendance_record" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."attendance_record";
CREATE POLICY "tenant_isolation" ON "public"."attendance_record"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

ALTER TABLE "public"."attendance_correction" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."attendance_correction";
CREATE POLICY "tenant_isolation" ON "public"."attendance_correction"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

ALTER TABLE "public"."attendance_period_register" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."attendance_period_register";
CREATE POLICY "tenant_isolation" ON "public"."attendance_period_register"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

ALTER TABLE "public"."attendance_period_record" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."attendance_period_record";
CREATE POLICY "tenant_isolation" ON "public"."attendance_period_record"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

