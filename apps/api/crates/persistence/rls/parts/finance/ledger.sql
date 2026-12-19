-- Row-level security for the finance ledger (migration 0003). Same form and same contract as
-- ../enable.sql: the second defence behind the application's own workspace checks, applied by an
-- operator, never by a migration. Every table carries its own workspace_id, so each policy reads it
-- directly and none depends on a parent.
--
-- The API's database role should also be limited to what it needs: SELECT and INSERT on
-- ledger_journal, ledger_line and ledger_provider_event (they are never updated or deleted), and
-- SELECT, INSERT and UPDATE on ledger_account and ledger_sequence.

ALTER TABLE "public"."ledger_account" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."ledger_account";
CREATE POLICY "tenant_isolation" ON "public"."ledger_account"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

ALTER TABLE "public"."ledger_sequence" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."ledger_sequence";
CREATE POLICY "tenant_isolation" ON "public"."ledger_sequence"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

ALTER TABLE "public"."ledger_journal" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."ledger_journal";
CREATE POLICY "tenant_isolation" ON "public"."ledger_journal"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

ALTER TABLE "public"."ledger_line" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."ledger_line";
CREATE POLICY "tenant_isolation" ON "public"."ledger_line"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

ALTER TABLE "public"."ledger_provider_event" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."ledger_provider_event";
CREATE POLICY "tenant_isolation" ON "public"."ledger_provider_event"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));
