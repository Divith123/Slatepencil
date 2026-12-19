-- Row-level security for the hostel: the second defence behind the application's own workspace
-- checks. Same form as ../enable.sql; applied with it by an operator at cut-over.

ALTER TABLE "public"."hostel_building" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."hostel_building";
CREATE POLICY "tenant_isolation" ON "public"."hostel_building"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

ALTER TABLE "public"."hostel_room" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."hostel_room";
CREATE POLICY "tenant_isolation" ON "public"."hostel_room"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

ALTER TABLE "public"."hostel_bed" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."hostel_bed";
CREATE POLICY "tenant_isolation" ON "public"."hostel_bed"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

ALTER TABLE "public"."hostel_allocation" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."hostel_allocation";
CREATE POLICY "tenant_isolation" ON "public"."hostel_allocation"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

ALTER TABLE "public"."hostel_leave" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."hostel_leave";
CREATE POLICY "tenant_isolation" ON "public"."hostel_leave"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

ALTER TABLE "public"."hostel_roll_call" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."hostel_roll_call";
CREATE POLICY "tenant_isolation" ON "public"."hostel_roll_call"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));
