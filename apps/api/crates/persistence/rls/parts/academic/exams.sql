-- Row-level security for the exam tables that rollover.sql does not cover (it covers `exam`,
-- `exam_student` and `student_year`): the second defence behind the application's own workspace
-- checks. Same form and same contract as ../enable.sql; applied by the operator at cut-over. These two
-- tables carry no workspace of their own and are scoped through their parent, whose own policy applies.

ALTER TABLE "public"."exam_paper" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."exam_paper";
CREATE POLICY "tenant_isolation" ON "public"."exam_paper"
    USING (EXISTS (SELECT 1 FROM "public"."exam" p WHERE p."id" = "exam_paper"."exam_id"))
    WITH CHECK (EXISTS (SELECT 1 FROM "public"."exam" p WHERE p."id" = "exam_paper"."exam_id"));

ALTER TABLE "public"."exam_mark" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."exam_mark";
CREATE POLICY "tenant_isolation" ON "public"."exam_mark"
    USING (EXISTS (SELECT 1 FROM "public"."exam_paper" p WHERE p."id" = "exam_mark"."paper_id"))
    WITH CHECK (EXISTS (SELECT 1 FROM "public"."exam_paper" p WHERE p."id" = "exam_mark"."paper_id"));
