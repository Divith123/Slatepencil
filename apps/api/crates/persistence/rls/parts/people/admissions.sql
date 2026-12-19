-- Row-level security for the admissions, forms and requests modules. Same form as enable.sql.

ALTER TABLE "public"."applicant" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."applicant";
CREATE POLICY "tenant_isolation" ON "public"."applicant"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

ALTER TABLE "public"."form" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."form";
CREATE POLICY "tenant_isolation" ON "public"."form"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

ALTER TABLE "public"."service_request" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."service_request";
CREATE POLICY "tenant_isolation" ON "public"."service_request"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

ALTER TABLE "public"."service_request_counter" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."service_request_counter";
CREATE POLICY "tenant_isolation" ON "public"."service_request_counter"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

ALTER TABLE "public"."service_request_update" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."service_request_update";
CREATE POLICY "tenant_isolation" ON "public"."service_request_update"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

ALTER TABLE "public"."applicant_document" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."applicant_document";
CREATE POLICY "tenant_isolation" ON "public"."applicant_document"
    USING (EXISTS (SELECT 1 FROM "public"."applicant" p WHERE p."id" = "applicant_document"."applicant_id"))
    WITH CHECK (EXISTS (SELECT 1 FROM "public"."applicant" p WHERE p."id" = "applicant_document"."applicant_id"));

ALTER TABLE "public"."form_class" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."form_class";
CREATE POLICY "tenant_isolation" ON "public"."form_class"
    USING (EXISTS (SELECT 1 FROM "public"."form" p WHERE p."id" = "form_class"."form_id"))
    WITH CHECK (EXISTS (SELECT 1 FROM "public"."form" p WHERE p."id" = "form_class"."form_id"));

ALTER TABLE "public"."form_recipient" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."form_recipient";
CREATE POLICY "tenant_isolation" ON "public"."form_recipient"
    USING (EXISTS (SELECT 1 FROM "public"."form" p WHERE p."id" = "form_recipient"."form_id"))
    WITH CHECK (EXISTS (SELECT 1 FROM "public"."form" p WHERE p."id" = "form_recipient"."form_id"));

ALTER TABLE "public"."form_response" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."form_response";
CREATE POLICY "tenant_isolation" ON "public"."form_response"
    USING (EXISTS (SELECT 1 FROM "public"."form" p WHERE p."id" = "form_response"."form_id"))
    WITH CHECK (EXISTS (SELECT 1 FROM "public"."form" p WHERE p."id" = "form_response"."form_id"));

ALTER TABLE "public"."form_reviewer" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."form_reviewer";
CREATE POLICY "tenant_isolation" ON "public"."form_reviewer"
    USING (EXISTS (SELECT 1 FROM "public"."form" p WHERE p."id" = "form_reviewer"."form_id"))
    WITH CHECK (EXISTS (SELECT 1 FROM "public"."form" p WHERE p."id" = "form_reviewer"."form_id"));

ALTER TABLE "public"."form_version" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."form_version";
CREATE POLICY "tenant_isolation" ON "public"."form_version"
    USING (EXISTS (SELECT 1 FROM "public"."form" p WHERE p."id" = "form_version"."form_id"))
    WITH CHECK (EXISTS (SELECT 1 FROM "public"."form" p WHERE p."id" = "form_version"."form_id"));

-- Tables these modules read or write that belong to other modules. Another part may already enable them;
-- apply each statement once.

ALTER TABLE "public"."certificate" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."certificate";
CREATE POLICY "tenant_isolation" ON "public"."certificate"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

ALTER TABLE "public"."attendance_record" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."attendance_record";
CREATE POLICY "tenant_isolation" ON "public"."attendance_record"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

ALTER TABLE "public"."record_task" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."record_task";
CREATE POLICY "tenant_isolation" ON "public"."record_task"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

ALTER TABLE "public"."record_note" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."record_note";
CREATE POLICY "tenant_isolation" ON "public"."record_note"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

ALTER TABLE "public"."record_meeting" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."record_meeting";
CREATE POLICY "tenant_isolation" ON "public"."record_meeting"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

ALTER TABLE "public"."record_file" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."record_file";
CREATE POLICY "tenant_isolation" ON "public"."record_file"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

ALTER TABLE "public"."guardian" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."guardian";
CREATE POLICY "tenant_isolation" ON "public"."guardian"
    USING (EXISTS (SELECT 1 FROM "public"."student" p WHERE p."id" = "guardian"."student_id"))
    WITH CHECK (EXISTS (SELECT 1 FROM "public"."student" p WHERE p."id" = "guardian"."student_id"));
