-- Row-level security: the second defence behind the application's own workspace checks.
--
-- NOT a migration. It is applied by the test harness and, at cut-over, by an operator, because
-- enabling RLS changes what every non-owner role can see, and the legacy API still shares the
-- database. Apply it when the legacy API is retired, or after it too sets `app.workspace_id`.
--
-- Contract with the Rust API (see crates/persistence/src/tenant.rs):
--   * every request runs in a transaction that did
--       select set_config('app.workspace_id', <workspace of the verified session>, true)
--   * the connection role is not the table owner, not a superuser and not BYPASSRLS
--   * a missing setting matches nothing: `current_setting(..., true)` is NULL, NULL = x is not true
--
-- Tables are added here as each module is ported; the ones below back the fee receipt slice. The tables
-- of the modules ported later are in `parts/<module>.sql`: every statement there can be run twice, so an
-- operator applies this file and then every file in `parts/`, in any order.

ALTER TABLE "public"."fee_payment" ENABLE ROW LEVEL SECURITY;
CREATE POLICY "tenant_isolation" ON "public"."fee_payment"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

ALTER TABLE "public"."fee_charge" ENABLE ROW LEVEL SECURITY;
CREATE POLICY "tenant_isolation" ON "public"."fee_charge"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

ALTER TABLE "public"."fee_receipt_counter" ENABLE ROW LEVEL SECURITY;
CREATE POLICY "tenant_isolation" ON "public"."fee_receipt_counter"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

ALTER TABLE "public"."student" ENABLE ROW LEVEL SECURITY;
CREATE POLICY "tenant_isolation" ON "public"."student"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

ALTER TABLE "public"."school_class" ENABLE ROW LEVEL SECURITY;
CREATE POLICY "tenant_isolation" ON "public"."school_class"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

ALTER TABLE "public"."record_activity" ENABLE ROW LEVEL SECURITY;
CREATE POLICY "tenant_isolation" ON "public"."record_activity"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

ALTER TABLE "public"."outbox_event" ENABLE ROW LEVEL SECURITY;
CREATE POLICY "tenant_isolation" ON "public"."outbox_event"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

ALTER TABLE "public"."idempotency_key" ENABLE ROW LEVEL SECURITY;
CREATE POLICY "tenant_isolation" ON "public"."idempotency_key"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

ALTER TABLE "public"."fee_refund" ENABLE ROW LEVEL SECURITY;
CREATE POLICY "tenant_isolation" ON "public"."fee_refund"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

ALTER TABLE "public"."fee_payment_line" ENABLE ROW LEVEL SECURITY;
CREATE POLICY "tenant_isolation" ON "public"."fee_payment_line"
    USING (EXISTS (
        SELECT 1 FROM "public"."fee_payment" p
         WHERE p."id" = "payment_id" AND p."workspace_id" = current_setting('app.workspace_id', true)))
    WITH CHECK (EXISTS (
        SELECT 1 FROM "public"."fee_payment" p
         WHERE p."id" = "payment_id" AND p."workspace_id" = current_setting('app.workspace_id', true)));

-- Tables that carry no workspace_id of their own are scoped through their parent. The parent is itself
-- protected, so the subquery only ever sees the current institution's rows.
ALTER TABLE "public"."class_section" ENABLE ROW LEVEL SECURITY;
CREATE POLICY "tenant_isolation" ON "public"."class_section"
    USING (EXISTS (SELECT 1 FROM "public"."school_class" c WHERE c."id" = "class_section"."class_id"))
    WITH CHECK (EXISTS (SELECT 1 FROM "public"."school_class" c WHERE c."id" = "class_section"."class_id"));

ALTER TABLE "public"."academic_year" ENABLE ROW LEVEL SECURITY;
CREATE POLICY "tenant_isolation" ON "public"."academic_year"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

ALTER TABLE "public"."academic_year_event" ENABLE ROW LEVEL SECURITY;
CREATE POLICY "tenant_isolation" ON "public"."academic_year_event"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

ALTER TABLE "public"."academic_period" ENABLE ROW LEVEL SECURITY;
CREATE POLICY "tenant_isolation" ON "public"."academic_period"
    USING (EXISTS (SELECT 1 FROM "public"."academic_year" y WHERE y."id" = "academic_period"."academic_year_id"))
    WITH CHECK (EXISTS (SELECT 1 FROM "public"."academic_year" y WHERE y."id" = "academic_period"."academic_year_id"));

ALTER TABLE "public"."academic_calendar_event" ENABLE ROW LEVEL SECURITY;
CREATE POLICY "tenant_isolation" ON "public"."academic_calendar_event"
    USING (EXISTS (SELECT 1 FROM "public"."academic_year" y WHERE y."id" = "academic_calendar_event"."academic_year_id"))
    WITH CHECK (EXISTS (SELECT 1 FROM "public"."academic_year" y WHERE y."id" = "academic_calendar_event"."academic_year_id"));

-- The library, and the staff list it lends to.
ALTER TABLE "public"."library_book" ENABLE ROW LEVEL SECURITY;
CREATE POLICY "tenant_isolation" ON "public"."library_book"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

ALTER TABLE "public"."library_loan" ENABLE ROW LEVEL SECURITY;
CREATE POLICY "tenant_isolation" ON "public"."library_loan"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

ALTER TABLE "public"."library_rule" ENABLE ROW LEVEL SECURITY;
CREATE POLICY "tenant_isolation" ON "public"."library_rule"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

ALTER TABLE "public"."staff_member" ENABLE ROW LEVEL SECURITY;
CREATE POLICY "tenant_isolation" ON "public"."staff_member"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));
