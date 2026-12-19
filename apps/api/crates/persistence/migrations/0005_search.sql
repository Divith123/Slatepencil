-- Scoped search over people and classes:
-- PostgreSQL trigram indexes on the fields a person types, so a name matches anywhere in it.
-- Only names and numbers a register already shows are indexed; no medical or safeguarding text is.
-- Additive: nothing here changes a table.

CREATE EXTENSION IF NOT EXISTS pg_trgm;

CREATE INDEX "student_name_trgm_idx" ON "public"."student"
    USING gin ((lower("first_name" || ' ' || "last_name" || ' ' || coalesce("admission_number", ''))) gin_trgm_ops);

CREATE INDEX "staff_member_name_trgm_idx" ON "public"."staff_member"
    USING gin ((lower("first_name" || ' ' || "last_name" || ' ' || coalesce("employee_id", ''))) gin_trgm_ops);

CREATE INDEX "school_class_name_trgm_idx" ON "public"."school_class"
    USING gin ((lower("name")) gin_trgm_ops);
