-- Row-level security for the certificate tables. Same form as ../enable.sql; applied with it at cut-over.
-- Each statement can be run twice: the policy is dropped before it is made.

ALTER TABLE "public"."certificate_counter" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."certificate_counter";
CREATE POLICY "tenant_isolation" ON "public"."certificate_counter"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

ALTER TABLE "public"."certificate_template" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."certificate_template";
CREATE POLICY "tenant_isolation" ON "public"."certificate_template"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

ALTER TABLE "public"."certificate_template_version" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."certificate_template_version";
CREATE POLICY "tenant_isolation" ON "public"."certificate_template_version"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

-- `certificate` itself is covered by admissions.sql. The public check (`GET /v1/certificate-checks/{code}`) has no
-- institution to name: it sets `app.certificate_code` to the code it was handed and may read the one issued or
-- revoked certificate that carries it, and nothing else. A draft has no code and is never matched.
ALTER TABLE "public"."certificate" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "public_check" ON "public"."certificate";
CREATE POLICY "public_check" ON "public"."certificate" FOR SELECT
    USING ("verification_code" IS NOT NULL AND "verification_code" <> '' AND "status" <> 'draft'
           AND "verification_code" = current_setting('app.certificate_code', true));
