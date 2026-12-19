-- Row-level security for the notice tables. Same form as ../enable.sql; applied with it at cut-over.
-- Each statement can be run twice: the policy is dropped before it is made.

ALTER TABLE "public"."notice" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."notice";
CREATE POLICY "tenant_isolation" ON "public"."notice"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

ALTER TABLE "public"."notice_class" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."notice_class";
CREATE POLICY "tenant_isolation" ON "public"."notice_class"
    USING (EXISTS (SELECT 1 FROM "public"."notice" p WHERE p."id" = "notice_class"."notice_id"))
    WITH CHECK (EXISTS (SELECT 1 FROM "public"."notice" p WHERE p."id" = "notice_class"."notice_id"));

ALTER TABLE "public"."notice_receipt" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."notice_receipt";
CREATE POLICY "tenant_isolation" ON "public"."notice_receipt"
    USING (EXISTS (SELECT 1 FROM "public"."notice" p WHERE p."id" = "notice_receipt"."notice_id"))
    WITH CHECK (EXISTS (SELECT 1 FROM "public"."notice" p WHERE p."id" = "notice_receipt"."notice_id"));
