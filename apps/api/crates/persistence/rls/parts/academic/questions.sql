-- Row-level security for the question bank: the second defence behind the application's own
-- workspace checks. Same form and same contract as ../enable.sql; applied by the operator at
-- cut-over. `paper_draw_question` carries no workspace of its own and is scoped through its paper.

ALTER TABLE "public"."question" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."question";
CREATE POLICY "tenant_isolation" ON "public"."question"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

ALTER TABLE "public"."question_version" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."question_version";
CREATE POLICY "tenant_isolation" ON "public"."question_version"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

ALTER TABLE "public"."question_event" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."question_event";
CREATE POLICY "tenant_isolation" ON "public"."question_event"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

ALTER TABLE "public"."paper_blueprint" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."paper_blueprint";
CREATE POLICY "tenant_isolation" ON "public"."paper_blueprint"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

ALTER TABLE "public"."paper_draw" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."paper_draw";
CREATE POLICY "tenant_isolation" ON "public"."paper_draw"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

ALTER TABLE "public"."paper_draw_question" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."paper_draw_question";
CREATE POLICY "tenant_isolation" ON "public"."paper_draw_question"
    USING (EXISTS (SELECT 1 FROM "public"."paper_draw" p WHERE p."id" = "paper_draw_question"."draw_id"))
    WITH CHECK (EXISTS (SELECT 1 FROM "public"."paper_draw" p WHERE p."id" = "paper_draw_question"."draw_id"));
