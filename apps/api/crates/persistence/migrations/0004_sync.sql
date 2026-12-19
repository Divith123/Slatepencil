-- Offline sync and device push.
-- Additive: nothing here changes a table that exists.

-- What changed in a view, in order. A cursor names a position in this log; a deleted or revoked
-- resource is a `tombstone` row so a client purges it instead of discovering that it is missing.
CREATE TABLE "public"."sync_change" (
    "seq" bigserial PRIMARY KEY,
    "workspace_id" text NOT NULL REFERENCES "public"."workspace" ("id") ON DELETE CASCADE,
    "view" text NOT NULL,
    "resource_type" text NOT NULL,
    "resource_id" text NOT NULL,
    "revision" bigint NOT NULL DEFAULT 0,
    "change" text NOT NULL CHECK ("change" IN ('upsert', 'tombstone')),
    "payload" jsonb,
    "created_at" timestamptz NOT NULL DEFAULT now()
);

CREATE INDEX "sync_change_scan_idx" ON "public"."sync_change" ("workspace_id", "view", "seq");

-- The answer to a device operation, kept for good: the same op id sent again gets this back, and a
-- different payload under the same op id is a conflict, never a second application.
CREATE TABLE "public"."operation_receipt" (
    "workspace_id" text NOT NULL REFERENCES "public"."workspace" ("id") ON DELETE CASCADE,
    "subject_id" text NOT NULL,
    "op_id" text NOT NULL,
    "kind" text NOT NULL,
    "payload_hash" text NOT NULL,
    "outcome" text NOT NULL CHECK ("outcome" IN ('accepted', 'rejected', 'conflict')),
    "detail" jsonb NOT NULL DEFAULT '{}'::jsonb,
    "server_revision" bigint,
    "created_at" timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY ("workspace_id", "op_id")
);

-- A phone's native push token (APNs or FCM), scoped to the person, the institution and the install.
CREATE TABLE "public"."push_token" (
    "workspace_id" text NOT NULL REFERENCES "public"."workspace" ("id") ON DELETE CASCADE,
    "subject_id" text NOT NULL,
    "installation_id" text NOT NULL,
    "platform" text NOT NULL CHECK ("platform" IN ('apns', 'fcm')),
    "token" text NOT NULL,
    "created_at" timestamptz NOT NULL DEFAULT now(),
    "revoked_at" timestamptz,
    PRIMARY KEY ("workspace_id", "installation_id")
);

CREATE INDEX "push_token_subject_idx" ON "public"."push_token" ("workspace_id", "subject_id")
    WHERE "revoked_at" IS NULL;

-- The change log is written by the database in the same transaction as the change it records, so
-- every write path leaves its trace: a notice shown to the team, a register taken or corrected.
CREATE FUNCTION "public"."sync_log_notice"() RETURNS trigger
    LANGUAGE plpgsql SECURITY DEFINER SET search_path = public AS $$
DECLARE
    shown boolean;
    was_shown boolean := false;
BEGIN
    IF TG_OP <> 'INSERT' THEN
        was_shown := OLD.published_at IS NOT NULL AND OLD.audience IN ('staff', 'all');
    END IF;
    IF TG_OP = 'DELETE' THEN
        shown := false;
    ELSE
        shown := NEW.published_at IS NOT NULL AND NEW.audience IN ('staff', 'all');
    END IF;
    IF shown THEN
        INSERT INTO sync_change (workspace_id, view, resource_type, resource_id, revision, change, payload)
        VALUES (NEW.workspace_id, 'notices', 'notice', NEW.id, NEW.revision, 'upsert',
                jsonb_build_object('title', NEW.title, 'body', NEW.body,
                                   'requireAcknowledgement', NEW.require_acknowledgement,
                                   'expiresOn', NEW.expires_on));
    ELSIF was_shown THEN
        INSERT INTO sync_change (workspace_id, view, resource_type, resource_id, revision, change)
        VALUES (OLD.workspace_id, 'notices', 'notice', OLD.id, OLD.revision, 'tombstone');
    END IF;
    RETURN NULL;
END $$;

CREATE TRIGGER "notice_sync_log" AFTER INSERT OR UPDATE OR DELETE ON "public"."notice"
    FOR EACH ROW EXECUTE FUNCTION "public"."sync_log_notice"();

CREATE FUNCTION "public"."sync_log_register"() RETURNS trigger
    LANGUAGE plpgsql SECURITY DEFINER SET search_path = public AS $$
BEGIN
    INSERT INTO sync_change (workspace_id, view, resource_type, resource_id, revision, change, payload)
    VALUES (NEW.workspace_id, 'attendance.roster', 'register',
            NEW.class_id || ':' || coalesce(NEW.section_id, '-') || ':' || NEW.date::text,
            NEW.revision, 'upsert',
            jsonb_build_object('classId', NEW.class_id, 'sectionId', NEW.section_id, 'date', NEW.date));
    RETURN NULL;
END $$;

CREATE TRIGGER "attendance_register_sync_log" AFTER INSERT OR UPDATE ON "public"."attendance_register"
    FOR EACH ROW EXECUTE FUNCTION "public"."sync_log_register"();
