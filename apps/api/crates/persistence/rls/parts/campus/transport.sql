-- Row-level security for transport: the second defence behind the application's own workspace
-- checks. Same form as ../enable.sql; applied with it by an operator at cut-over. `transport_route`,
-- `transport_stop` and `transport_allocation` are in bulk.sql.

ALTER TABLE "public"."transport_vehicle" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."transport_vehicle";
CREATE POLICY "tenant_isolation" ON "public"."transport_vehicle"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

ALTER TABLE "public"."transport_boarding" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."transport_boarding";
CREATE POLICY "tenant_isolation" ON "public"."transport_boarding"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));
