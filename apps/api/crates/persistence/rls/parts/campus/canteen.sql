-- Row-level security for the canteen: the second defence behind the application's own workspace
-- checks. Same form as ../enable.sql; applied with it by an operator at cut-over.

ALTER TABLE "public"."canteen_cover" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."canteen_cover";
CREATE POLICY "tenant_isolation" ON "public"."canteen_cover"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

ALTER TABLE "public"."canteen_diet" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."canteen_diet";
CREATE POLICY "tenant_isolation" ON "public"."canteen_diet"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

ALTER TABLE "public"."canteen_enrolment" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."canteen_enrolment";
CREATE POLICY "tenant_isolation" ON "public"."canteen_enrolment"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

ALTER TABLE "public"."canteen_event" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."canteen_event";
CREATE POLICY "tenant_isolation" ON "public"."canteen_event"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

ALTER TABLE "public"."canteen_item" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."canteen_item";
CREATE POLICY "tenant_isolation" ON "public"."canteen_item"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

ALTER TABLE "public"."canteen_ledger" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."canteen_ledger";
CREATE POLICY "tenant_isolation" ON "public"."canteen_ledger"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

ALTER TABLE "public"."canteen_order" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."canteen_order";
CREATE POLICY "tenant_isolation" ON "public"."canteen_order"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

ALTER TABLE "public"."canteen_order_counter" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."canteen_order_counter";
CREATE POLICY "tenant_isolation" ON "public"."canteen_order_counter"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

ALTER TABLE "public"."canteen_plan" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."canteen_plan";
CREATE POLICY "tenant_isolation" ON "public"."canteen_plan"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

ALTER TABLE "public"."canteen_wallet" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."canteen_wallet";
CREATE POLICY "tenant_isolation" ON "public"."canteen_wallet"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

-- Order lines carry no workspace_id of their own: they are scoped through their order.
ALTER TABLE "public"."canteen_order_line" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."canteen_order_line";
CREATE POLICY "tenant_isolation" ON "public"."canteen_order_line"
    USING (EXISTS (
        SELECT 1 FROM "public"."canteen_order" p
         WHERE p."id" = "order_id" AND p."workspace_id" = current_setting('app.workspace_id', true)))
    WITH CHECK (EXISTS (
        SELECT 1 FROM "public"."canteen_order" p
         WHERE p."id" = "order_id" AND p."workspace_id" = current_setting('app.workspace_id', true)));
