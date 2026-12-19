-- Row-level security for the fee structure (see ../enable.sql for the contract).

ALTER TABLE "public"."fee_item" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."fee_item";
CREATE POLICY "tenant_isolation" ON "public"."fee_item"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));
