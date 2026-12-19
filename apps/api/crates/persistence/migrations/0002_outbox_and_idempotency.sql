-- Tables the Rust API owns. Additive: the legacy API neither reads nor writes them.

-- The transactional outbox. A row is written in the same transaction as the business change it
-- announces, so the announcement exists if and only if the change does. Workers lease rows with
-- FOR UPDATE SKIP LOCKED; `fence` grows on every lease so a worker that lost its lease cannot
-- acknowledge the row afterwards.
CREATE TABLE "public"."outbox_event" (
    "id" uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    "workspace_id" text NOT NULL REFERENCES "public"."workspace" ("id") ON DELETE CASCADE,
    "topic" text NOT NULL,
    "aggregate_type" text NOT NULL,
    "aggregate_id" text NOT NULL,
    "payload" jsonb NOT NULL,
    "created_at" timestamptz NOT NULL DEFAULT now(),
    "available_at" timestamptz NOT NULL DEFAULT now(),
    "attempts" integer NOT NULL DEFAULT 0,
    "leased_by" text,
    "lease_expires_at" timestamptz,
    "fence" bigint NOT NULL DEFAULT 0,
    "delivered_at" timestamptz,
    "dead_at" timestamptz,
    "last_error" text,
    CONSTRAINT "outbox_event_state_check" CHECK (NOT ("delivered_at" IS NOT NULL AND "dead_at" IS NOT NULL))
);

CREATE INDEX "outbox_event_ready_idx" ON "public"."outbox_event" ("available_at")
    WHERE "delivered_at" IS NULL AND "dead_at" IS NULL;

CREATE INDEX "outbox_event_workspace_idx" ON "public"."outbox_event" ("workspace_id", "created_at");

-- What a caller's Idempotency-Key stood for. The key is scoped to the workspace and the operation;
-- the payload hash makes a reused key with different content a conflict instead of a silent replay.
CREATE TABLE "public"."idempotency_key" (
    "workspace_id" text NOT NULL REFERENCES "public"."workspace" ("id") ON DELETE CASCADE,
    "operation" text NOT NULL,
    "key" text NOT NULL,
    "payload_hash" text NOT NULL,
    "resource_type" text NOT NULL,
    "resource_id" text NOT NULL,
    "created_at" timestamptz NOT NULL DEFAULT now(),
    "expires_at" timestamptz NOT NULL DEFAULT (now() + interval '30 days'),
    PRIMARY KEY ("workspace_id", "operation", "key")
);
