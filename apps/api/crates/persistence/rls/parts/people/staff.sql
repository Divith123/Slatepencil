-- Row-level security for the tables the staff routes touch that enable.sql does not cover yet. Same form
-- and same contract as enable.sql: applied by the harness and, at cut-over, by an operator.
--
-- `workspace_invitation` and `workspace_member` are left out on purpose: the sign-in path reads a
-- person's memberships and an invitation by its token before any workspace is known.


ALTER TABLE "public"."security_event" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."security_event";
CREATE POLICY "tenant_isolation" ON "public"."security_event"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

ALTER TABLE "public"."data_import" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."data_import";
CREATE POLICY "tenant_isolation" ON "public"."data_import"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

