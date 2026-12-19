-- The finance ledger: immutable, balanced double entry. The legacy API neither reads nor writes these
-- tables; the Rust API does.
--
-- TWIN of apps/api/drizzle/0059_ledger.sql. The two files hold the same statements, and
-- `bun run rust:baseline` fails until they build the same schema. Change both or neither.
--
-- What the database enforces, whatever the writer is:
--   * every journal entry has 2 to 200 lines and its debits equal its credits in every currency, checked
--     by a deferred constraint trigger, so an unbalanced entry fails at COMMIT;
--   * a posted entry, its lines and the provider events are never updated, deleted or truncated;
--     a correction is a new entry that mirrors the original and points at it (`reversal_of`), at most once;
--   * lines can only be added in the transaction that inserts their entry;
--   * a line's workspace, entry and account belong together (composite foreign keys), and its currency is
--     the account's currency;
--   * an idempotency key is used once per workspace, for ever (unlike `idempotency_key`, which expires).
--
-- A data-only restore of these tables needs `pg_restore --disable-triggers`, because it loads lines in
-- transactions other than their entry's. A schema+data restore is unaffected: triggers come last.
--
-- Row-level security for these tables is in `rls/parts/finance/ledger.sql`; like `rls/enable.sql` it is applied
-- by an operator, not by a migration. The API's role should hold only SELECT and INSERT on
-- `ledger_journal`, `ledger_line` and `ledger_provider_event`.

CREATE TABLE "public"."ledger_account" (
    "id" text PRIMARY KEY,
    "workspace_id" text NOT NULL REFERENCES "public"."workspace" ("id"),
    "code" text NOT NULL,
    "name" text NOT NULL,
    "kind" text NOT NULL,
    "currency" text NOT NULL,
    "created_at" timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT "ledger_account_code_key" UNIQUE ("workspace_id", "code"),
    CONSTRAINT "ledger_account_currency_key" UNIQUE ("workspace_id", "id", "currency"),
    CONSTRAINT "ledger_account_kind_check" CHECK ("kind" IN ('asset', 'liability', 'equity', 'income', 'expense')),
    CONSTRAINT "ledger_account_currency_check" CHECK ("currency" ~ '^[A-Z]{3}$'),
    CONSTRAINT "ledger_account_code_check" CHECK ("code" ~ '^[A-Za-z0-9._:-]{1,32}$'),
    CONSTRAINT "ledger_account_name_check" CHECK (char_length(btrim("name")) BETWEEN 1 AND 120)
);

-- The next posting number of a workspace. Posting locks this row first, so postings of one workspace are
-- numbered 1, 2, 3 ... without gaps and in the order they commit, and two requests with the same
-- idempotency key meet here instead of racing.
CREATE TABLE "public"."ledger_sequence" (
    "workspace_id" text PRIMARY KEY REFERENCES "public"."workspace" ("id"),
    "last_seq" bigint NOT NULL DEFAULT 0,
    CONSTRAINT "ledger_sequence_check" CHECK ("last_seq" >= 0)
);

CREATE TABLE "public"."ledger_journal" (
    "id" text PRIMARY KEY,
    "workspace_id" text NOT NULL REFERENCES "public"."workspace" ("id"),
    "seq" bigint NOT NULL,
    "ledger_date" date NOT NULL,
    "source_type" text NOT NULL,
    "source_id" text NOT NULL,
    "memo" text NOT NULL DEFAULT '',
    "actor" text NOT NULL,
    "approval_ref" text,
    "policy_version" text NOT NULL,
    "idempotency_key" text NOT NULL,
    "content_hash" text NOT NULL,
    "reversal_of" text,
    "posted_at" timestamptz NOT NULL DEFAULT now(),
    "posted_in" xid8 NOT NULL DEFAULT pg_current_xact_id(),
    CONSTRAINT "ledger_journal_workspace_key" UNIQUE ("workspace_id", "id"),
    CONSTRAINT "ledger_journal_seq_key" UNIQUE ("workspace_id", "seq"),
    CONSTRAINT "ledger_journal_idempotency_key" UNIQUE ("workspace_id", "idempotency_key"),
    CONSTRAINT "ledger_journal_reversal_fkey" FOREIGN KEY ("workspace_id", "reversal_of")
        REFERENCES "public"."ledger_journal" ("workspace_id", "id"),
    CONSTRAINT "ledger_journal_seq_check" CHECK ("seq" >= 1),
    CONSTRAINT "ledger_journal_source_check" CHECK (
        "source_type" ~ '^[A-Za-z0-9._:-]{1,64}$' AND "source_id" ~ '^[A-Za-z0-9._:-]{1,128}$'),
    CONSTRAINT "ledger_journal_memo_check" CHECK (char_length("memo") <= 500),
    CONSTRAINT "ledger_journal_actor_check" CHECK (
        "actor" ~ '^[A-Za-z0-9._:-]{1,128}$'
        AND ("approval_ref" IS NULL OR "approval_ref" ~ '^[A-Za-z0-9._:-]{1,128}$')
        AND "policy_version" ~ '^[A-Za-z0-9._:-]{1,64}$'),
    CONSTRAINT "ledger_journal_key_check" CHECK ("idempotency_key" ~ '^[A-Za-z0-9._:-]{8,64}$'),
    CONSTRAINT "ledger_journal_hash_check" CHECK ("content_hash" ~ '^[0-9a-f]{64}$'),
    CONSTRAINT "ledger_journal_reversal_check" CHECK ("reversal_of" IS NULL OR "reversal_of" <> "id")
);

-- An entry is reversed at most once.
CREATE UNIQUE INDEX "ledger_journal_reversal_of_key" ON "public"."ledger_journal" ("workspace_id", "reversal_of")
    WHERE "reversal_of" IS NOT NULL;
CREATE INDEX "ledger_journal_source_idx" ON "public"."ledger_journal" ("workspace_id", "source_type", "source_id");
CREATE INDEX "ledger_journal_date_idx" ON "public"."ledger_journal" ("workspace_id", "ledger_date", "seq");

CREATE TABLE "public"."ledger_line" (
    "journal_id" text NOT NULL,
    "line_no" integer NOT NULL,
    "workspace_id" text NOT NULL,
    "account_id" text NOT NULL,
    "currency" text NOT NULL,
    "debit_minor" bigint NOT NULL DEFAULT 0,
    "credit_minor" bigint NOT NULL DEFAULT 0,
    "memo" text,
    PRIMARY KEY ("journal_id", "line_no"),
    CONSTRAINT "ledger_line_journal_fkey" FOREIGN KEY ("workspace_id", "journal_id")
        REFERENCES "public"."ledger_journal" ("workspace_id", "id"),
    CONSTRAINT "ledger_line_account_fkey" FOREIGN KEY ("workspace_id", "account_id", "currency")
        REFERENCES "public"."ledger_account" ("workspace_id", "id", "currency"),
    CONSTRAINT "ledger_line_number_check" CHECK ("line_no" BETWEEN 1 AND 200),
    CONSTRAINT "ledger_line_one_side_check" CHECK (
        ("debit_minor" > 0 AND "credit_minor" = 0) OR ("debit_minor" = 0 AND "credit_minor" > 0)),
    CONSTRAINT "ledger_line_safe_check" CHECK (
        "debit_minor" <= 9007199254740991 AND "credit_minor" <= 9007199254740991),
    CONSTRAINT "ledger_line_currency_check" CHECK ("currency" ~ '^[A-Z]{3}$'),
    CONSTRAINT "ledger_line_memo_check" CHECK ("memo" IS NULL OR char_length("memo") <= 500)
);

CREATE INDEX "ledger_line_account_idx" ON "public"."ledger_line" ("workspace_id", "account_id", "currency");

-- A provider event (a payment webhook) is accounted for once. The primary key is what makes a replayed
-- webhook unable to post twice; the journal it produced is the other half of the proof.
CREATE TABLE "public"."ledger_provider_event" (
    "workspace_id" text NOT NULL REFERENCES "public"."workspace" ("id"),
    "provider" text NOT NULL,
    "external_id" text NOT NULL,
    "reference" text NOT NULL,
    "provider_status" text NOT NULL,
    "content_hash" text NOT NULL,
    "journal_id" text NOT NULL,
    "recorded_at" timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY ("workspace_id", "provider", "external_id"),
    CONSTRAINT "ledger_provider_event_journal_key" UNIQUE ("workspace_id", "journal_id"),
    CONSTRAINT "ledger_provider_event_journal_fkey" FOREIGN KEY ("workspace_id", "journal_id")
        REFERENCES "public"."ledger_journal" ("workspace_id", "id"),
    CONSTRAINT "ledger_provider_event_text_check" CHECK (
        "provider" ~ '^[A-Za-z0-9._:-]{1,32}$'
        AND "provider_status" ~ '^[A-Za-z0-9._:-]{1,32}$'
        AND "external_id" ~ '^[!-~]{1,128}$'
        AND "reference" ~ '^[!-~]{1,128}$'),
    CONSTRAINT "ledger_provider_event_hash_check" CHECK ("content_hash" ~ '^[0-9a-f]{64}$')
);

CREATE INDEX "ledger_provider_event_reference_idx" ON "public"."ledger_provider_event" ("workspace_id", "provider", "reference");

-- Posted rows are never changed. The API reports this as a bug (500), not as something a person did.
CREATE FUNCTION "public"."ledger_refuse_change"() RETURNS trigger
    LANGUAGE plpgsql AS $$
BEGIN
    RAISE EXCEPTION 'ledger: % on % is refused; posted rows are never changed, post a reversing entry instead',
        TG_OP, TG_TABLE_NAME USING ERRCODE = 'restrict_violation';
END;
$$;

CREATE TRIGGER "ledger_journal_immutable" BEFORE UPDATE OR DELETE ON "public"."ledger_journal"
    FOR EACH ROW EXECUTE FUNCTION "public"."ledger_refuse_change"();
CREATE TRIGGER "ledger_journal_no_truncate" BEFORE TRUNCATE ON "public"."ledger_journal"
    FOR EACH STATEMENT EXECUTE FUNCTION "public"."ledger_refuse_change"();
CREATE TRIGGER "ledger_line_immutable" BEFORE UPDATE OR DELETE ON "public"."ledger_line"
    FOR EACH ROW EXECUTE FUNCTION "public"."ledger_refuse_change"();
CREATE TRIGGER "ledger_line_no_truncate" BEFORE TRUNCATE ON "public"."ledger_line"
    FOR EACH STATEMENT EXECUTE FUNCTION "public"."ledger_refuse_change"();
CREATE TRIGGER "ledger_provider_event_immutable" BEFORE UPDATE OR DELETE ON "public"."ledger_provider_event"
    FOR EACH ROW EXECUTE FUNCTION "public"."ledger_refuse_change"();
CREATE TRIGGER "ledger_provider_event_no_truncate" BEFORE TRUNCATE ON "public"."ledger_provider_event"
    FOR EACH STATEMENT EXECUTE FUNCTION "public"."ledger_refuse_change"();

-- An account can be renamed; what it is, where it is and what it is called in reports cannot change once
-- lines may exist.
CREATE FUNCTION "public"."ledger_account_guard"() RETURNS trigger
    LANGUAGE plpgsql AS $$
BEGIN
    IF NEW."id" IS DISTINCT FROM OLD."id"
        OR NEW."workspace_id" IS DISTINCT FROM OLD."workspace_id"
        OR NEW."code" IS DISTINCT FROM OLD."code"
        OR NEW."kind" IS DISTINCT FROM OLD."kind"
        OR NEW."currency" IS DISTINCT FROM OLD."currency" THEN
        RAISE EXCEPTION 'ledger: the id, workspace, code, kind and currency of account % cannot change', OLD."id"
            USING ERRCODE = 'restrict_violation';
    END IF;
    RETURN NEW;
END;
$$;

CREATE TRIGGER "ledger_account_stable" BEFORE UPDATE ON "public"."ledger_account"
    FOR EACH ROW EXECUTE FUNCTION "public"."ledger_account_guard"();

-- Lines belong to the transaction that posts their entry. Without this a later transaction could add a
-- balanced pair to an old entry and the deferred balance check would not notice.
CREATE FUNCTION "public"."ledger_line_guard"() RETURNS trigger
    LANGUAGE plpgsql AS $$
BEGIN
    IF NOT EXISTS (
        SELECT 1 FROM "public"."ledger_journal" j
         WHERE j."id" = NEW."journal_id" AND j."posted_in" = pg_current_xact_id()
    ) THEN
        RAISE EXCEPTION 'ledger: lines can only be added in the transaction that posts their entry (%)', NEW."journal_id"
            USING ERRCODE = 'restrict_violation';
    END IF;
    RETURN NEW;
END;
$$;

CREATE TRIGGER "ledger_line_same_transaction" BEFORE INSERT ON "public"."ledger_line"
    FOR EACH ROW EXECUTE FUNCTION "public"."ledger_line_guard"();

-- The balance check. It runs at COMMIT (the trigger is deferred), when the entry and all its lines exist.
CREATE FUNCTION "public"."ledger_journal_check"() RETURNS trigger
    LANGUAGE plpgsql AS $$
DECLARE
    line_count integer;
    imbalance record;
BEGIN
    SELECT count(*) INTO line_count FROM "public"."ledger_line" WHERE "journal_id" = NEW."id";
    IF line_count < 2 OR line_count > 200 THEN
        RAISE EXCEPTION 'ledger: entry % has % lines; an entry has 2 to 200', NEW."id", line_count
            USING ERRCODE = 'check_violation';
    END IF;

    SELECT l."currency", sum(l."debit_minor") AS debit, sum(l."credit_minor") AS credit INTO imbalance
      FROM "public"."ledger_line" l
     WHERE l."journal_id" = NEW."id"
     GROUP BY l."currency"
    HAVING sum(l."debit_minor") <> sum(l."credit_minor")
     LIMIT 1;
    IF FOUND THEN
        RAISE EXCEPTION 'ledger: entry % does not balance in %: debits %, credits %',
            NEW."id", imbalance."currency", imbalance.debit, imbalance.credit
            USING ERRCODE = 'check_violation';
    END IF;

    IF NEW."reversal_of" IS NOT NULL THEN
        IF EXISTS (
            SELECT 1 FROM "public"."ledger_journal" o
             WHERE o."id" = NEW."reversal_of" AND o."reversal_of" IS NOT NULL
        ) THEN
            RAISE EXCEPTION 'ledger: entry % reverses a reversal; post a new entry instead', NEW."id"
                USING ERRCODE = 'check_violation';
        END IF;
        IF EXISTS (
            SELECT 1
              FROM (SELECT "account_id", "currency", sum("debit_minor") AS debit, sum("credit_minor") AS credit
                      FROM "public"."ledger_line" WHERE "journal_id" = NEW."id" GROUP BY 1, 2) r
              FULL JOIN (SELECT "account_id", "currency", sum("debit_minor") AS debit, sum("credit_minor") AS credit
                           FROM "public"."ledger_line" WHERE "journal_id" = NEW."reversal_of" GROUP BY 1, 2) o
                USING ("account_id", "currency")
             WHERE r.debit IS DISTINCT FROM o.credit OR r.credit IS DISTINCT FROM o.debit
        ) THEN
            RAISE EXCEPTION 'ledger: entry % does not mirror the entry % it reverses', NEW."id", NEW."reversal_of"
                USING ERRCODE = 'check_violation';
        END IF;
    END IF;
    RETURN NULL;
END;
$$;

CREATE CONSTRAINT TRIGGER "ledger_journal_balanced" AFTER INSERT ON "public"."ledger_journal"
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION "public"."ledger_journal_check"();
