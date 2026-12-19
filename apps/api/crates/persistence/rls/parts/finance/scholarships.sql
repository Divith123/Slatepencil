-- Row-level security for scholarships (see ../enable.sql for the contract).

ALTER TABLE "public"."scholarship_scheme" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."scholarship_scheme";
CREATE POLICY "tenant_isolation" ON "public"."scholarship_scheme"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

ALTER TABLE "public"."scholarship_award" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."scholarship_award";
CREATE POLICY "tenant_isolation" ON "public"."scholarship_award"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

ALTER TABLE "public"."scholarship_adjustment" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."scholarship_adjustment";
CREATE POLICY "tenant_isolation" ON "public"."scholarship_adjustment"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));
