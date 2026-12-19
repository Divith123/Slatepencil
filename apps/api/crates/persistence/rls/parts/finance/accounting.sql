-- Row-level security for the pay tables the journal reads (see ../enable.sql for the contract).
-- The payroll module owns them: apply each policy once if its part names them too.

ALTER TABLE "public"."pay_run" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."pay_run";
CREATE POLICY "tenant_isolation" ON "public"."pay_run"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

ALTER TABLE "public"."payslip" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."payslip";
CREATE POLICY "tenant_isolation" ON "public"."payslip"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));
