-- Row-level security for the message tables. Same form as ../enable.sql; applied with it at cut-over.
-- Each statement can be run twice: the policy is dropped before it is made.

ALTER TABLE "public"."conversation" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."conversation";
CREATE POLICY "tenant_isolation" ON "public"."conversation"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

ALTER TABLE "public"."conversation_staff" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."conversation_staff";
CREATE POLICY "tenant_isolation" ON "public"."conversation_staff"
    USING (EXISTS (SELECT 1 FROM "public"."conversation" p WHERE p."id" = "conversation_staff"."conversation_id"))
    WITH CHECK (EXISTS (SELECT 1 FROM "public"."conversation" p WHERE p."id" = "conversation_staff"."conversation_id"));

ALTER TABLE "public"."conversation_reader" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."conversation_reader";
CREATE POLICY "tenant_isolation" ON "public"."conversation_reader"
    USING (EXISTS (SELECT 1 FROM "public"."conversation" p WHERE p."id" = "conversation_reader"."conversation_id"))
    WITH CHECK (EXISTS (SELECT 1 FROM "public"."conversation" p WHERE p."id" = "conversation_reader"."conversation_id"));

ALTER TABLE "public"."conversation_message" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."conversation_message";
CREATE POLICY "tenant_isolation" ON "public"."conversation_message"
    USING (EXISTS (SELECT 1 FROM "public"."conversation" p WHERE p."id" = "conversation_message"."conversation_id"))
    WITH CHECK (EXISTS (SELECT 1 FROM "public"."conversation" p WHERE p."id" = "conversation_message"."conversation_id"));

ALTER TABLE "public"."message_delivery" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."message_delivery";
CREATE POLICY "tenant_isolation" ON "public"."message_delivery"
    USING (EXISTS (SELECT 1 FROM "public"."conversation_message" p WHERE p."id" = "message_delivery"."message_id"))
    WITH CHECK (EXISTS (SELECT 1 FROM "public"."conversation_message" p WHERE p."id" = "message_delivery"."message_id"));
