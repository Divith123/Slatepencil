-- Row-level security for ID cards: the second defence behind the application's own workspace
-- checks. Same form as ../enable.sql; applied with it by an operator at cut-over.

ALTER TABLE "public"."card_counter" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."card_counter";
CREATE POLICY "tenant_isolation" ON "public"."card_counter"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

ALTER TABLE "public"."card_credential" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."card_credential";
CREATE POLICY "tenant_isolation" ON "public"."card_credential"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

ALTER TABLE "public"."card_event" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."card_event";
CREATE POLICY "tenant_isolation" ON "public"."card_event"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

ALTER TABLE "public"."card_scan" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."card_scan";
CREATE POLICY "tenant_isolation" ON "public"."card_scan"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

ALTER TABLE "public"."card_template" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."card_template";
CREATE POLICY "tenant_isolation" ON "public"."card_template"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

ALTER TABLE "public"."card_zone" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."card_zone";
CREATE POLICY "tenant_isolation" ON "public"."card_zone"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

-- A card's access rows carry no workspace_id of their own: they are scoped through the card.
ALTER TABLE "public"."card_access" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."card_access";
CREATE POLICY "tenant_isolation" ON "public"."card_access"
    USING (EXISTS (
        SELECT 1 FROM "public"."card_credential" p
         WHERE p."id" = "credential_id" AND p."workspace_id" = current_setting('app.workspace_id', true)))
    WITH CHECK (EXISTS (
        SELECT 1 FROM "public"."card_credential" p
         WHERE p."id" = "credential_id" AND p."workspace_id" = current_setting('app.workspace_id', true)));
