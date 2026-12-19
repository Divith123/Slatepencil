-- Row-level security for the integrations tables (API keys, webhooks, their deliveries and the audit). Same form as ../enable.sql; applied with it at cut-over.
-- Each statement can be run twice: the policy is dropped before it is made.

ALTER TABLE "public"."integration_webhook" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."integration_webhook";
CREATE POLICY "tenant_isolation" ON "public"."integration_webhook"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

ALTER TABLE "public"."integration_delivery" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."integration_delivery";
CREATE POLICY "tenant_isolation" ON "public"."integration_delivery"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

ALTER TABLE "public"."integration_audit" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."integration_audit";
CREATE POLICY "tenant_isolation" ON "public"."integration_audit"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

ALTER TABLE "public"."integration_client" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."integration_client";
CREATE POLICY "tenant_isolation" ON "public"."integration_client"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

-- A request that carries an API key does not know its institution yet: the key names it. The lookup
-- sets `app.key_hash` to the hash of the key it was given (`select set_config('app.key_hash', ..., true)`)
-- and may then read the one row that holds that hash, whichever institution it is in. It reads
-- nothing else, and a missing setting matches nothing.
DROP POLICY IF EXISTS "key_lookup" ON "public"."integration_client";
CREATE POLICY "key_lookup" ON "public"."integration_client" FOR SELECT
    USING ("key_hash" = current_setting('app.key_hash', true)
        OR ("previous_key_hash" IS NOT NULL AND "previous_key_hash" = current_setting('app.key_hash', true)));

-- The background sender (crates/integration) takes deliveries of every institution, so it must connect
-- as a role these policies do not bind (a BYPASSRLS role, or the table owner).
