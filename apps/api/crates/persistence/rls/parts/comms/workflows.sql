-- Row-level security for the workflow tables (flows, cases and their history). Same form as ../enable.sql; applied with it at cut-over.
-- Each statement can be run twice: the policy is dropped before it is made.

ALTER TABLE "public"."workflow_flow" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."workflow_flow";
CREATE POLICY "tenant_isolation" ON "public"."workflow_flow"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

ALTER TABLE "public"."workflow_case" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."workflow_case";
CREATE POLICY "tenant_isolation" ON "public"."workflow_case"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

ALTER TABLE "public"."workflow_event" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."workflow_event";
CREATE POLICY "tenant_isolation" ON "public"."workflow_event"
    USING (EXISTS (SELECT 1 FROM "public"."workflow_case" p WHERE p."id" = "workflow_event"."case_id"))
    WITH CHECK (EXISTS (SELECT 1 FROM "public"."workflow_case" p WHERE p."id" = "workflow_event"."case_id"));
