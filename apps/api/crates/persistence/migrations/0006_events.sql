-- Events and clubs. Additive: nothing here changes a table that exists.
--
-- Row-level security is part of this migration, not a separate operator step: a table made here is
-- protected from its first moment on every installation, so nobody has to remember to apply it.
--
-- A registration points at the one existing student or staff record, never at a copy of a person
-- (the invariant of M37): `num_nonnulls(student_id, staff_id) = 1`, as the library's loans do.

CREATE TABLE "public"."club" (
    "id" text PRIMARY KEY,
    "workspace_id" text NOT NULL REFERENCES "public"."workspace" ("id") ON DELETE CASCADE,
    "name" text NOT NULL,
    "description" text NOT NULL DEFAULT '',
    "meets" text NOT NULL DEFAULT '',
    "advisor_id" text REFERENCES "public"."staff_member" ("id") ON DELETE SET NULL,
    "capacity" integer CHECK ("capacity" IS NULL OR "capacity" > 0),
    "status" text NOT NULL DEFAULT 'active' CHECK ("status" IN ('active', 'archived')),
    "created_by_id" text,
    "created_by_name" text NOT NULL DEFAULT '',
    "created_at" timestamptz NOT NULL DEFAULT now(),
    "updated_at" timestamptz NOT NULL DEFAULT now(),
    "revision" integer NOT NULL DEFAULT 1
);

-- Two live clubs may not share a name, whatever the capitals.
CREATE UNIQUE INDEX "club_name_key" ON "public"."club" ("workspace_id", lower("name"))
    WHERE "status" = 'active';
CREATE INDEX "club_list_idx" ON "public"."club" ("workspace_id", "status");

CREATE TABLE "public"."club_member" (
    "club_id" text NOT NULL REFERENCES "public"."club" ("id") ON DELETE CASCADE,
    "student_id" text NOT NULL REFERENCES "public"."student" ("id") ON DELETE CASCADE,
    "workspace_id" text NOT NULL REFERENCES "public"."workspace" ("id") ON DELETE CASCADE,
    "role" text NOT NULL DEFAULT 'member' CHECK ("role" IN ('member', 'captain', 'secretary')),
    "joined_on" date NOT NULL,
    "created_at" timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY ("club_id", "student_id")
);

CREATE INDEX "club_member_student_idx" ON "public"."club_member" ("workspace_id", "student_id");

CREATE TABLE "public"."event" (
    "id" text PRIMARY KEY,
    "workspace_id" text NOT NULL REFERENCES "public"."workspace" ("id") ON DELETE CASCADE,
    "club_id" text REFERENCES "public"."club" ("id") ON DELETE SET NULL,
    "title" text NOT NULL,
    "kind" text NOT NULL DEFAULT 'event' CHECK ("kind" IN ('event', 'competition')),
    "description" text NOT NULL DEFAULT '',
    "venue" text NOT NULL DEFAULT '',
    "audience" text NOT NULL DEFAULT 'everyone' CHECK ("audience" IN ('everyone', 'students', 'staff')),
    "starts_on" date NOT NULL,
    "ends_on" date NOT NULL,
    "start_time" text,
    "end_time" text,
    "capacity" integer CHECK ("capacity" IS NULL OR "capacity" > 0),
    "closes_on" date,
    "status" text NOT NULL DEFAULT 'draft' CHECK ("status" IN ('draft', 'published', 'cancelled')),
    "published_at" timestamptz,
    "cancelled_at" timestamptz,
    "cancel_reason" text NOT NULL DEFAULT '',
    "created_by_id" text,
    "created_by_name" text NOT NULL DEFAULT '',
    "created_at" timestamptz NOT NULL DEFAULT now(),
    "updated_at" timestamptz NOT NULL DEFAULT now(),
    "revision" integer NOT NULL DEFAULT 1,
    CONSTRAINT "event_days_check" CHECK ("ends_on" >= "starts_on"),
    CONSTRAINT "event_closes_check" CHECK ("closes_on" IS NULL OR "closes_on" <= "ends_on"),
    -- A draft was never published; anything else was. Whether it is coming, under way or over is
    -- read from its days, never stored.
    CONSTRAINT "event_published_check" CHECK (("status" = 'draft') = ("published_at" IS NULL)),
    CONSTRAINT "event_cancelled_check" CHECK (("status" = 'cancelled') = ("cancelled_at" IS NOT NULL))
);

CREATE INDEX "event_list_idx" ON "public"."event" ("workspace_id", "status", "starts_on");
CREATE INDEX "event_calendar_idx" ON "public"."event" ("workspace_id", "starts_on", "ends_on")
    WHERE "status" = 'published';
CREATE INDEX "event_club_idx" ON "public"."event" ("club_id") WHERE "club_id" IS NOT NULL;

CREATE TABLE "public"."event_registration" (
    "id" text PRIMARY KEY,
    "workspace_id" text NOT NULL REFERENCES "public"."workspace" ("id") ON DELETE CASCADE,
    "event_id" text NOT NULL REFERENCES "public"."event" ("id") ON DELETE CASCADE,
    "student_id" text REFERENCES "public"."student" ("id") ON DELETE CASCADE,
    "staff_id" text REFERENCES "public"."staff_member" ("id") ON DELETE CASCADE,
    "status" text NOT NULL DEFAULT 'registered' CHECK ("status" IN ('registered', 'waitlisted')),
    "checked_in_at" timestamptz,
    "checked_in_by_name" text NOT NULL DEFAULT '',
    "created_by_id" text,
    "created_by_name" text NOT NULL DEFAULT '',
    "created_at" timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT "event_registration_person_check" CHECK (num_nonnulls("student_id", "staff_id") = 1),
    -- Only someone who holds a place can be marked present.
    CONSTRAINT "event_registration_present_check" CHECK ("checked_in_at" IS NULL OR "status" = 'registered')
);

-- One place per person per event, whichever way the person was found.
CREATE UNIQUE INDEX "event_registration_student_key" ON "public"."event_registration" ("event_id", "student_id")
    WHERE "student_id" IS NOT NULL;
CREATE UNIQUE INDEX "event_registration_staff_key" ON "public"."event_registration" ("event_id", "staff_id")
    WHERE "staff_id" IS NOT NULL;
-- The waiting list is served in the order people joined it.
CREATE INDEX "event_registration_queue_idx" ON "public"."event_registration" ("event_id", "status", "created_at", "id");
CREATE INDEX "event_registration_student_idx" ON "public"."event_registration" ("workspace_id", "student_id")
    WHERE "student_id" IS NOT NULL;
CREATE INDEX "event_registration_staff_idx" ON "public"."event_registration" ("workspace_id", "staff_id")
    WHERE "staff_id" IS NOT NULL;

ALTER TABLE "public"."club" ENABLE ROW LEVEL SECURITY;
CREATE POLICY "tenant_isolation" ON "public"."club"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

ALTER TABLE "public"."club_member" ENABLE ROW LEVEL SECURITY;
CREATE POLICY "tenant_isolation" ON "public"."club_member"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

ALTER TABLE "public"."event" ENABLE ROW LEVEL SECURITY;
CREATE POLICY "tenant_isolation" ON "public"."event"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));

ALTER TABLE "public"."event_registration" ENABLE ROW LEVEL SECURITY;
CREATE POLICY "tenant_isolation" ON "public"."event_registration"
    USING ("workspace_id" = current_setting('app.workspace_id', true))
    WITH CHECK ("workspace_id" = current_setting('app.workspace_id', true));
