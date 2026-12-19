-- Row-level security for the tables a rollover writes or reads that enable.sql does not cover yet
-- (see ../enable.sql for the contract). `exam` and `exam_student` are also read by the exams module,
-- and `student_year` by the student profile: apply each policy once if another part names them too.

ALTER TABLE "public"."student_year" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."student_year";
CREATE POLICY "tenant_isolation" ON "public"."student_year"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

ALTER TABLE "public"."exam" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."exam";
CREATE POLICY "tenant_isolation" ON "public"."exam"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

ALTER TABLE "public"."exam_student" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "tenant_isolation" ON "public"."exam_student";
CREATE POLICY "tenant_isolation" ON "public"."exam_student"
    USING (EXISTS (SELECT 1 FROM "public"."exam" p WHERE p."id" = "exam_student"."exam_id"))
    WITH CHECK (EXISTS (SELECT 1 FROM "public"."exam" p WHERE p."id" = "exam_student"."exam_id"));
