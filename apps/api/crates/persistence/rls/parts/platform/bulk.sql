-- Row-level security for the tables the spreadsheet imports write that no other part covers. Same form as ../enable.sql; applied with it at cut-over.
-- Each statement can be run twice: the policy is dropped before it is made.

ALTER TABLE "public"."data_import" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."data_import";
CREATE POLICY "tenant_isolation" ON "public"."data_import"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

ALTER TABLE "public"."subject" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."subject";
CREATE POLICY "tenant_isolation" ON "public"."subject"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

ALTER TABLE "public"."fee_item" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."fee_item";
CREATE POLICY "tenant_isolation" ON "public"."fee_item"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

ALTER TABLE "public"."applicant" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."applicant";
CREATE POLICY "tenant_isolation" ON "public"."applicant"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

ALTER TABLE "public"."applicant_document" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."applicant_document";
CREATE POLICY "tenant_isolation" ON "public"."applicant_document"
    USING (EXISTS (SELECT 1 FROM "public"."applicant" p WHERE p."id" = "applicant_document"."applicant_id"))
    WITH CHECK (EXISTS (SELECT 1 FROM "public"."applicant" p WHERE p."id" = "applicant_document"."applicant_id"));

ALTER TABLE "public"."guardian" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."guardian";
CREATE POLICY "tenant_isolation" ON "public"."guardian"
    USING (EXISTS (SELECT 1 FROM "public"."student" p WHERE p."id" = "guardian"."student_id"))
    WITH CHECK (EXISTS (SELECT 1 FROM "public"."student" p WHERE p."id" = "guardian"."student_id"));

ALTER TABLE "public"."transport_route" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."transport_route";
CREATE POLICY "tenant_isolation" ON "public"."transport_route"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

ALTER TABLE "public"."transport_stop" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."transport_stop";
CREATE POLICY "tenant_isolation" ON "public"."transport_stop"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

ALTER TABLE "public"."transport_allocation" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."transport_allocation";
CREATE POLICY "tenant_isolation" ON "public"."transport_allocation"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

ALTER TABLE "public"."workspace_invitation" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."workspace_invitation";
CREATE POLICY "tenant_isolation" ON "public"."workspace_invitation"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

ALTER TABLE "public"."security_event" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."security_event";
CREATE POLICY "tenant_isolation" ON "public"."security_event"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));
