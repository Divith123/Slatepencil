-- Row-level security for the gate and the pickups: the second defence behind the application's own
-- workspace checks. Same form as ../enable.sql; applied with it by an operator at cut-over.

ALTER TABLE "public"."gate_appointment" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."gate_appointment";
CREATE POLICY "tenant_isolation" ON "public"."gate_appointment"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

ALTER TABLE "public"."gate_event" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."gate_event";
CREATE POLICY "tenant_isolation" ON "public"."gate_event"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

ALTER TABLE "public"."gate_pickup_permission" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."gate_pickup_permission";
CREATE POLICY "tenant_isolation" ON "public"."gate_pickup_permission"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

ALTER TABLE "public"."gate_release" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."gate_release";
CREATE POLICY "tenant_isolation" ON "public"."gate_release"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

ALTER TABLE "public"."gate_visit" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."gate_visit";
CREATE POLICY "tenant_isolation" ON "public"."gate_visit"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));
