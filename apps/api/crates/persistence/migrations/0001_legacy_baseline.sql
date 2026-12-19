-- Baseline: the schema the legacy Drizzle migrations 0000-0058 produce, taken with pg_dump
-- --schema-only from a database those migrations were replayed into, restored once and dumped again
-- (PostgreSQL 18). Statements are schema-qualified, so they do not depend on the session
-- search_path. The `drizzle` bookkeeping schema is not part of it: SQLx keeps its own
-- `_sqlx_migrations`.
--
-- Regenerate with `node scripts/check-rust-baseline.mjs --write`. Do not edit by hand. Changes to
-- the schema from here on are NEW migration files.

--
-- PostgreSQL database dump
--


-- Dumped from database version 18.6 (Homebrew)
-- Dumped by pg_dump version 18.6 (Homebrew)




--
-- Name: academic_calendar_event; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."academic_calendar_event" (
    "id" "text" NOT NULL,
    "academic_year_id" "text" NOT NULL,
    "title" "text" NOT NULL,
    "event_type" "text" DEFAULT 'event'::"text" NOT NULL,
    "start_date" "date" NOT NULL,
    "end_date" "date" NOT NULL,
    "description" "text" DEFAULT ''::"text" NOT NULL,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "updated_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "start_time" "text",
    "end_time" "text",
    "location" "text" DEFAULT ''::"text" NOT NULL,
    "audience" "text" DEFAULT 'everyone'::"text" NOT NULL,
    "created_by_name" "text" DEFAULT ''::"text" NOT NULL,
    CONSTRAINT "academic_calendar_event_audience_check" CHECK (("audience" = ANY (ARRAY['everyone'::"text", 'staff'::"text"]))),
    CONSTRAINT "academic_calendar_event_dates_check" CHECK (("end_date" >= "start_date")),
    CONSTRAINT "academic_calendar_event_times_check" CHECK (((("start_time" IS NULL) AND ("end_time" IS NULL)) OR (("start_time" IS NOT NULL) AND ("end_time" IS NOT NULL) AND ("start_date" = "end_date") AND ("end_time" > "start_time"))))
);


--
-- Name: academic_period; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."academic_period" (
    "id" "text" NOT NULL,
    "academic_year_id" "text" NOT NULL,
    "name" "text" NOT NULL,
    "type" "text" DEFAULT 'term'::"text" NOT NULL,
    "sequence" integer DEFAULT 1 NOT NULL,
    "start_date" "date" NOT NULL,
    "end_date" "date" NOT NULL,
    "status" "text" DEFAULT 'upcoming'::"text" NOT NULL,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "updated_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    CONSTRAINT "academic_period_status_check" CHECK (("status" = ANY (ARRAY['upcoming'::"text", 'active'::"text", 'completed'::"text"])))
);


--
-- Name: academic_year; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."academic_year" (
    "id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "name" "text" NOT NULL,
    "start_date" "date" NOT NULL,
    "end_date" "date" NOT NULL,
    "status" "text" DEFAULT 'upcoming'::"text" NOT NULL,
    "working_week" "jsonb" DEFAULT '[]'::"jsonb" NOT NULL,
    "saturday_off" "text" DEFAULT 'none'::"text" NOT NULL,
    "closed_at" timestamp without time zone,
    "reopened_at" timestamp without time zone,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "updated_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    CONSTRAINT "academic_year_status_check" CHECK (("status" = ANY (ARRAY['upcoming'::"text", 'current'::"text", 'completed'::"text", 'archived'::"text"])))
);


--
-- Name: academic_year_event; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."academic_year_event" (
    "id" "text" NOT NULL,
    "academic_year_id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "action" "text" NOT NULL,
    "reason" "text" DEFAULT ''::"text" NOT NULL,
    "actor_id" "text" DEFAULT ''::"text" NOT NULL,
    "actor_name" "text" DEFAULT ''::"text" NOT NULL,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL
);


--
-- Name: account; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."account" (
    "id" "text" NOT NULL,
    "account_id" "text" NOT NULL,
    "provider_id" "text" NOT NULL,
    "user_id" "text" NOT NULL,
    "access_token" "text",
    "refresh_token" "text",
    "id_token" "text",
    "access_token_expires_at" timestamp without time zone,
    "refresh_token_expires_at" timestamp without time zone,
    "scope" "text",
    "password" "text",
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "updated_at" timestamp without time zone NOT NULL
);


--
-- Name: ai_message; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."ai_message" (
    "id" "text" NOT NULL,
    "thread_id" "text" NOT NULL,
    "role" "text" NOT NULL,
    "content" "text" NOT NULL,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL
);


--
-- Name: ai_thread; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."ai_thread" (
    "id" "text" NOT NULL,
    "user_id" "text" NOT NULL,
    "title" "text" DEFAULT ''::"text" NOT NULL,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "updated_at" timestamp without time zone DEFAULT "now"() NOT NULL
);


--
-- Name: applicant; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."applicant" (
    "id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "first_name" "text" NOT NULL,
    "last_name" "text" DEFAULT ''::"text" NOT NULL,
    "gender" "text",
    "date_of_birth" "date",
    "guardian_name" "text" DEFAULT ''::"text" NOT NULL,
    "guardian_relation" "text" DEFAULT 'guardian'::"text" NOT NULL,
    "phone" "text" DEFAULT ''::"text" NOT NULL,
    "email" "text" DEFAULT ''::"text" NOT NULL,
    "address" "text" DEFAULT ''::"text" NOT NULL,
    "class_id" "text",
    "offer_section_id" "text",
    "stage" "text" DEFAULT 'enquiry'::"text" NOT NULL,
    "source" "text" DEFAULT 'walk-in'::"text" NOT NULL,
    "enquired_on" "date" DEFAULT CURRENT_DATE NOT NULL,
    "applied_on" "date",
    "offered_on" "date",
    "closed_reason" "text" DEFAULT ''::"text" NOT NULL,
    "student_id" "text",
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "updated_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "campaign" "text" DEFAULT ''::"text" NOT NULL,
    "owner_id" "text",
    "owner_name" "text" DEFAULT ''::"text" NOT NULL,
    "contacted_on" "date"
);


--
-- Name: applicant_document; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."applicant_document" (
    "id" "text" NOT NULL,
    "applicant_id" "text" NOT NULL,
    "name" "text" NOT NULL,
    "status" "text" DEFAULT 'required'::"text" NOT NULL,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "updated_at" timestamp without time zone DEFAULT "now"() NOT NULL
);


--
-- Name: attendance_correction; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."attendance_correction" (
    "id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "class_id" "text" NOT NULL,
    "section_id" "text",
    "entry_id" "text",
    "date" "date" NOT NULL,
    "student_id" "text" NOT NULL,
    "prior_status" "text",
    "prior_note" "text" DEFAULT ''::"text" NOT NULL,
    "new_status" "text",
    "new_note" "text" DEFAULT ''::"text" NOT NULL,
    "reason" "text" DEFAULT ''::"text" NOT NULL,
    "actor_id" "text",
    "actor_name" "text" DEFAULT ''::"text" NOT NULL,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL
);


--
-- Name: attendance_period_record; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."attendance_period_record" (
    "id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "student_id" "text" NOT NULL,
    "date" "date" NOT NULL,
    "entry_id" "text" NOT NULL,
    "status" "text" NOT NULL,
    "note" "text" DEFAULT ''::"text" NOT NULL,
    "marked_by_id" "text",
    "marked_by_name" "text" DEFAULT ''::"text" NOT NULL,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "updated_at" timestamp without time zone DEFAULT "now"() NOT NULL
);


--
-- Name: attendance_period_register; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."attendance_period_register" (
    "id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "entry_id" "text" NOT NULL,
    "date" "date" NOT NULL,
    "posted_by_id" "text",
    "posted_by_name" "text" DEFAULT ''::"text" NOT NULL,
    "posted_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "corrected_by_id" "text",
    "corrected_by_name" "text" DEFAULT ''::"text" NOT NULL,
    "corrected_at" timestamp without time zone,
    "corrections" integer DEFAULT 0 NOT NULL,
    "revision" integer DEFAULT 0 NOT NULL,
    "last_batch_id" "text",
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "updated_at" timestamp without time zone DEFAULT "now"() NOT NULL
);


--
-- Name: attendance_record; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."attendance_record" (
    "id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "student_id" "text" NOT NULL,
    "date" "date" NOT NULL,
    "status" "text" NOT NULL,
    "note" "text" DEFAULT ''::"text" NOT NULL,
    "marked_by_id" "text",
    "marked_by_name" "text" DEFAULT ''::"text" NOT NULL,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "updated_at" timestamp without time zone DEFAULT "now"() NOT NULL
);


--
-- Name: attendance_register; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."attendance_register" (
    "id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "class_id" "text" NOT NULL,
    "section_id" "text",
    "date" "date" NOT NULL,
    "posted_by_id" "text",
    "posted_by_name" "text" DEFAULT ''::"text" NOT NULL,
    "posted_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "corrected_by_id" "text",
    "corrected_by_name" "text" DEFAULT ''::"text" NOT NULL,
    "corrected_at" timestamp without time zone,
    "corrections" integer DEFAULT 0 NOT NULL,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "updated_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "revision" integer DEFAULT 0 NOT NULL,
    "last_batch_id" "text"
);


--
-- Name: canteen_cover; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."canteen_cover" (
    "id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "student_id" "text" NOT NULL,
    "day" "date" NOT NULL,
    "slot" "text" NOT NULL,
    "enrolment_id" "text" NOT NULL,
    "order_id" "text" NOT NULL
);


--
-- Name: canteen_diet; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."canteen_diet" (
    "id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "student_id" "text" NOT NULL,
    "allergens" "text"[] DEFAULT '{}'::"text"[] NOT NULL,
    "diets" "text"[] DEFAULT '{}'::"text"[] NOT NULL,
    "note" "text" DEFAULT ''::"text" NOT NULL,
    "actor_id" "text",
    "actor_name" "text" DEFAULT ''::"text" NOT NULL,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "updated_at" timestamp without time zone DEFAULT "now"() NOT NULL
);


--
-- Name: canteen_enrolment; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."canteen_enrolment" (
    "id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "student_id" "text" NOT NULL,
    "plan_id" "text",
    "plan_name" "text" NOT NULL,
    "slot" "text" NOT NULL,
    "weekdays" integer,
    "price" bigint NOT NULL,
    "from_day" "date" NOT NULL,
    "to_day" "date" NOT NULL,
    "status" "text" DEFAULT 'active'::"text" NOT NULL,
    "cancelled_at" timestamp without time zone,
    "cancelled_by_name" "text" DEFAULT ''::"text" NOT NULL,
    "actor_id" "text",
    "actor_name" "text" DEFAULT ''::"text" NOT NULL,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "updated_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    CONSTRAINT "canteen_enrolment_period_check" CHECK (("to_day" >= "from_day")),
    CONSTRAINT "canteen_enrolment_price_check" CHECK (("price" > 0)),
    CONSTRAINT "canteen_enrolment_slot_check" CHECK (("slot" = ANY (ARRAY['breakfast'::"text", 'lunch'::"text", 'snack'::"text", 'dinner'::"text"]))),
    CONSTRAINT "canteen_enrolment_status_check" CHECK (("status" = ANY (ARRAY['active'::"text", 'cancelled'::"text"])))
);


--
-- Name: canteen_event; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."canteen_event" (
    "id" "text" NOT NULL,
    "seq" bigint NOT NULL,
    "workspace_id" "text" NOT NULL,
    "day" "date" NOT NULL,
    "at" timestamp without time zone NOT NULL,
    "kind" "text" NOT NULL,
    "summary" "text" NOT NULL,
    "student_id" "text",
    "actor_id" "text",
    "actor_name" "text" DEFAULT ''::"text" NOT NULL
);


--
-- Name: canteen_event_seq_seq; Type: SEQUENCE; Schema: public; Owner: -
--

ALTER TABLE "public"."canteen_event" ALTER COLUMN "seq" ADD GENERATED ALWAYS AS IDENTITY (
    SEQUENCE NAME "public"."canteen_event_seq_seq"
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1
);


--
-- Name: canteen_item; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."canteen_item" (
    "id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "name" "text" NOT NULL,
    "slot" "text" NOT NULL,
    "price" bigint NOT NULL,
    "allergens" "text"[] DEFAULT '{}'::"text"[] NOT NULL,
    "diets" "text"[] DEFAULT '{}'::"text"[] NOT NULL,
    "allergens_checked" boolean DEFAULT false NOT NULL,
    "plan_meal" boolean DEFAULT false NOT NULL,
    "weekdays" integer,
    "stock" integer,
    "available" boolean DEFAULT true NOT NULL,
    "retired_at" timestamp without time zone,
    "actor_id" "text",
    "actor_name" "text" DEFAULT ''::"text" NOT NULL,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "updated_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    CONSTRAINT "canteen_item_price_check" CHECK ((("price" >= 0) AND ("price" <= 100000000))),
    CONSTRAINT "canteen_item_slot_check" CHECK (("slot" = ANY (ARRAY['breakfast'::"text", 'lunch'::"text", 'snack'::"text", 'dinner'::"text"]))),
    CONSTRAINT "canteen_item_stock_check" CHECK ((("stock" IS NULL) OR ("stock" >= 0))),
    CONSTRAINT "canteen_item_weekdays_check" CHECK ((("weekdays" IS NULL) OR (("weekdays" >= 1) AND ("weekdays" <= 127))))
);


--
-- Name: canteen_ledger; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."canteen_ledger" (
    "id" "text" NOT NULL,
    "seq" bigint NOT NULL,
    "workspace_id" "text" NOT NULL,
    "wallet_id" "text" NOT NULL,
    "day" "date" NOT NULL,
    "at" timestamp without time zone NOT NULL,
    "kind" "text" NOT NULL,
    "delta" bigint NOT NULL,
    "balance_after" bigint NOT NULL,
    "order_id" "text",
    "enrolment_id" "text",
    "method" "text",
    "reference" "text" DEFAULT ''::"text" NOT NULL,
    "note" "text" DEFAULT ''::"text" NOT NULL,
    "client_request_id" "text",
    "actor_id" "text",
    "actor_name" "text" DEFAULT ''::"text" NOT NULL,
    CONSTRAINT "canteen_ledger_balance_check" CHECK (("balance_after" >= 0)),
    CONSTRAINT "canteen_ledger_delta_check" CHECK (((("kind" = ANY (ARRAY['topup'::"text", 'refund'::"text"])) AND ("delta" > 0)) OR (("kind" = ANY (ARRAY['purchase'::"text", 'plan'::"text"])) AND ("delta" < 0)) OR (("kind" = 'adjustment'::"text") AND ("delta" <> 0)))),
    CONSTRAINT "canteen_ledger_kind_check" CHECK (("kind" = ANY (ARRAY['topup'::"text", 'purchase'::"text", 'refund'::"text", 'plan'::"text", 'adjustment'::"text"]))),
    CONSTRAINT "canteen_ledger_link_check" CHECK (((("kind" = 'purchase'::"text") AND ("order_id" IS NOT NULL) AND ("enrolment_id" IS NULL)) OR (("kind" = 'plan'::"text") AND ("enrolment_id" IS NOT NULL) AND ("order_id" IS NULL)) OR (("kind" = 'refund'::"text") AND (("order_id" IS NULL) <> ("enrolment_id" IS NULL))) OR (("kind" = ANY (ARRAY['topup'::"text", 'adjustment'::"text"])) AND ("order_id" IS NULL) AND ("enrolment_id" IS NULL)))),
    CONSTRAINT "canteen_ledger_method_check" CHECK ((("method" IS NULL) OR ("method" = ANY (ARRAY['cash'::"text", 'card'::"text", 'online'::"text", 'bank-transfer'::"text", 'other'::"text"])))),
    CONSTRAINT "canteen_ledger_topup_check" CHECK ((("kind" <> 'topup'::"text") OR ("method" IS NOT NULL)))
);


--
-- Name: canteen_ledger_seq_seq; Type: SEQUENCE; Schema: public; Owner: -
--

ALTER TABLE "public"."canteen_ledger" ALTER COLUMN "seq" ADD GENERATED ALWAYS AS IDENTITY (
    SEQUENCE NAME "public"."canteen_ledger_seq_seq"
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1
);


--
-- Name: canteen_order; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."canteen_order" (
    "id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "number" integer NOT NULL,
    "student_id" "text",
    "student_name" "text" NOT NULL,
    "admission_number" "text" DEFAULT ''::"text" NOT NULL,
    "class_name" "text" DEFAULT ''::"text" NOT NULL,
    "day" "date" NOT NULL,
    "at" timestamp without time zone NOT NULL,
    "total" bigint NOT NULL,
    "status" "text" DEFAULT 'paid'::"text" NOT NULL,
    "refunded_at" timestamp without time zone,
    "refunded_by" "text",
    "refunded_by_name" "text" DEFAULT ''::"text" NOT NULL,
    "refund_reason" "text" DEFAULT ''::"text" NOT NULL,
    "client_request_id" "text",
    "actor_id" "text",
    "actor_name" "text" DEFAULT ''::"text" NOT NULL,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "updated_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    CONSTRAINT "canteen_order_refund_check" CHECK ((("status" = 'refunded'::"text") = ("refunded_at" IS NOT NULL))),
    CONSTRAINT "canteen_order_status_check" CHECK (("status" = ANY (ARRAY['paid'::"text", 'refunded'::"text"]))),
    CONSTRAINT "canteen_order_total_check" CHECK (("total" >= 0))
);


--
-- Name: canteen_order_counter; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."canteen_order_counter" (
    "workspace_id" "text" NOT NULL,
    "last" integer DEFAULT 0 NOT NULL
);


--
-- Name: canteen_order_line; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."canteen_order_line" (
    "id" "text" NOT NULL,
    "order_id" "text" NOT NULL,
    "item_id" "text",
    "name" "text" NOT NULL,
    "slot" "text" NOT NULL,
    "unit_price" bigint NOT NULL,
    "qty" integer NOT NULL,
    "covered_qty" integer DEFAULT 0 NOT NULL,
    "line_total" bigint NOT NULL,
    CONSTRAINT "canteen_order_line_cover_check" CHECK ((("covered_qty" >= 0) AND ("covered_qty" <= 1) AND ("covered_qty" <= "qty"))),
    CONSTRAINT "canteen_order_line_qty_check" CHECK ((("qty" >= 1) AND ("qty" <= 20))),
    CONSTRAINT "canteen_order_line_total_check" CHECK ((("unit_price" >= 0) AND ("line_total" = ("unit_price" * ("qty" - "covered_qty")))))
);


--
-- Name: canteen_plan; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."canteen_plan" (
    "id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "name" "text" NOT NULL,
    "slot" "text" NOT NULL,
    "price" bigint NOT NULL,
    "weekdays" integer,
    "retired_at" timestamp without time zone,
    "actor_id" "text",
    "actor_name" "text" DEFAULT ''::"text" NOT NULL,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "updated_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    CONSTRAINT "canteen_plan_price_check" CHECK ((("price" > 0) AND ("price" <= 100000000))),
    CONSTRAINT "canteen_plan_slot_check" CHECK (("slot" = ANY (ARRAY['breakfast'::"text", 'lunch'::"text", 'snack'::"text", 'dinner'::"text"]))),
    CONSTRAINT "canteen_plan_weekdays_check" CHECK ((("weekdays" IS NULL) OR (("weekdays" >= 1) AND ("weekdays" <= 127))))
);


--
-- Name: canteen_wallet; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."canteen_wallet" (
    "id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "student_id" "text" NOT NULL,
    "balance" bigint DEFAULT 0 NOT NULL,
    "daily_limit" bigint,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "updated_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    CONSTRAINT "canteen_wallet_balance_check" CHECK ((("balance" >= 0) AND ("balance" <= 1000000000))),
    CONSTRAINT "canteen_wallet_limit_check" CHECK ((("daily_limit" IS NULL) OR ("daily_limit" > 0)))
);


--
-- Name: card_access; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."card_access" (
    "id" "text" NOT NULL,
    "credential_id" "text" NOT NULL,
    "zone_id" "text" NOT NULL,
    "valid_from" "date",
    "valid_until" "date",
    "weekdays" integer,
    "from_time" time without time zone,
    "until_time" time without time zone,
    CONSTRAINT "card_access_days_check" CHECK ((("valid_from" IS NULL) OR ("valid_until" IS NULL) OR ("valid_until" >= "valid_from"))),
    CONSTRAINT "card_access_times_check" CHECK ((("from_time" IS NULL) OR ("until_time" IS NULL) OR ("until_time" > "from_time"))),
    CONSTRAINT "card_access_weekdays_check" CHECK ((("weekdays" IS NULL) OR (("weekdays" >= 1) AND ("weekdays" <= 127))))
);


--
-- Name: card_counter; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."card_counter" (
    "workspace_id" "text" NOT NULL,
    "last" integer DEFAULT 0 NOT NULL
);


--
-- Name: card_credential; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."card_credential" (
    "id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "number" integer NOT NULL,
    "holder_kind" "text" NOT NULL,
    "student_id" "text",
    "staff_id" "text",
    "holder_name" "text" NOT NULL,
    "holder_number" "text" DEFAULT ''::"text" NOT NULL,
    "holder_group" "text" DEFAULT ''::"text" NOT NULL,
    "template_id" "text",
    "template_name" "text" NOT NULL,
    "accent" "text" NOT NULL,
    "footer" "text" DEFAULT ''::"text" NOT NULL,
    "valid_from" "date" NOT NULL,
    "valid_until" "date" NOT NULL,
    "status" "text" DEFAULT 'active'::"text" NOT NULL,
    "issued_at" timestamp without time zone NOT NULL,
    "revoked_at" timestamp without time zone,
    "revoked_reason" "text",
    "revoked_note" "text" DEFAULT ''::"text" NOT NULL,
    "revoked_by" "text",
    "revoked_by_name" "text" DEFAULT ''::"text" NOT NULL,
    "replaces_id" "text",
    "actor_id" "text",
    "actor_name" "text" DEFAULT ''::"text" NOT NULL,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "updated_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    CONSTRAINT "card_credential_dates_check" CHECK (("valid_until" >= "valid_from")),
    CONSTRAINT "card_credential_holder_check" CHECK (("holder_kind" = ANY (ARRAY['student'::"text", 'staff'::"text"]))),
    CONSTRAINT "card_credential_one_holder_check" CHECK (((("holder_kind" = 'student'::"text") AND ("staff_id" IS NULL)) OR (("holder_kind" = 'staff'::"text") AND ("student_id" IS NULL)))),
    CONSTRAINT "card_credential_reason_check" CHECK ((("revoked_reason" IS NULL) OR ("revoked_reason" = ANY (ARRAY['lost'::"text", 'stolen'::"text", 'damaged'::"text", 'left'::"text", 'replaced'::"text", 'other'::"text"])))),
    CONSTRAINT "card_credential_revoked_check" CHECK (((("status" = 'revoked'::"text") = ("revoked_at" IS NOT NULL)) AND (("status" = 'revoked'::"text") = ("revoked_reason" IS NOT NULL)))),
    CONSTRAINT "card_credential_status_check" CHECK (("status" = ANY (ARRAY['active'::"text", 'revoked'::"text"])))
);


--
-- Name: card_event; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."card_event" (
    "id" "text" NOT NULL,
    "seq" bigint NOT NULL,
    "workspace_id" "text" NOT NULL,
    "day" "date" NOT NULL,
    "at" timestamp without time zone NOT NULL,
    "kind" "text" NOT NULL,
    "summary" "text" NOT NULL,
    "actor_id" "text",
    "actor_name" "text" DEFAULT ''::"text" NOT NULL
);


--
-- Name: card_event_seq_seq; Type: SEQUENCE; Schema: public; Owner: -
--

ALTER TABLE "public"."card_event" ALTER COLUMN "seq" ADD GENERATED ALWAYS AS IDENTITY (
    SEQUENCE NAME "public"."card_event_seq_seq"
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1
);


--
-- Name: card_scan; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."card_scan" (
    "id" "text" NOT NULL,
    "seq" bigint NOT NULL,
    "workspace_id" "text" NOT NULL,
    "day" "date" NOT NULL,
    "at" timestamp without time zone NOT NULL,
    "zone_id" "text",
    "zone_name" "text" DEFAULT ''::"text" NOT NULL,
    "credential_id" "text",
    "card_number" integer,
    "holder_name" "text" DEFAULT ''::"text" NOT NULL,
    "granted" boolean NOT NULL,
    "reason" "text",
    "actor_id" "text",
    "actor_name" "text" DEFAULT ''::"text" NOT NULL,
    CONSTRAINT "card_scan_reason_check" CHECK (("granted" = ("reason" IS NULL)))
);


--
-- Name: card_scan_seq_seq; Type: SEQUENCE; Schema: public; Owner: -
--

ALTER TABLE "public"."card_scan" ALTER COLUMN "seq" ADD GENERATED ALWAYS AS IDENTITY (
    SEQUENCE NAME "public"."card_scan_seq_seq"
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1
);


--
-- Name: card_template; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."card_template" (
    "id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "name" "text" NOT NULL,
    "holder" "text" NOT NULL,
    "valid_months" integer NOT NULL,
    "footer" "text" DEFAULT ''::"text" NOT NULL,
    "accent" "text" NOT NULL,
    "retired_at" timestamp without time zone,
    "actor_id" "text",
    "actor_name" "text" DEFAULT ''::"text" NOT NULL,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "updated_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    CONSTRAINT "card_template_holder_check" CHECK (("holder" = ANY (ARRAY['student'::"text", 'staff'::"text"]))),
    CONSTRAINT "card_template_months_check" CHECK ((("valid_months" >= 1) AND ("valid_months" <= 60)))
);


--
-- Name: card_zone; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."card_zone" (
    "id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "name" "text" NOT NULL,
    "default_for" "text" DEFAULT 'none'::"text" NOT NULL,
    "open" boolean DEFAULT true NOT NULL,
    "retired_at" timestamp without time zone,
    "actor_id" "text",
    "actor_name" "text" DEFAULT ''::"text" NOT NULL,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "updated_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    CONSTRAINT "card_zone_default_check" CHECK (("default_for" = ANY (ARRAY['none'::"text", 'students'::"text", 'staff'::"text", 'everyone'::"text"])))
);


--
-- Name: certificate; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."certificate" (
    "id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "template_id" "text" NOT NULL,
    "template_version_id" "text",
    "kind" "text" NOT NULL,
    "status" "text" DEFAULT 'draft'::"text" NOT NULL,
    "student_id" "text",
    "student_name" "text" NOT NULL,
    "class_name" "text" DEFAULT ''::"text" NOT NULL,
    "purpose" "text" DEFAULT ''::"text" NOT NULL,
    "remarks" "text" DEFAULT ''::"text" NOT NULL,
    "request_id" "text",
    "replaces_id" "text",
    "number" "text",
    "title" "text",
    "body" "text",
    "signatory_name" "text" DEFAULT ''::"text" NOT NULL,
    "signatory_title" "text" DEFAULT ''::"text" NOT NULL,
    "issued_on" "date",
    "verification_code" "text",
    "content_hash" "text",
    "prepared_by_member_id" "text",
    "prepared_by_name" "text" NOT NULL,
    "issued_at" timestamp without time zone,
    "issued_by_name" "text" DEFAULT ''::"text" NOT NULL,
    "revoked_at" timestamp without time zone,
    "revoked_by_name" "text" DEFAULT ''::"text" NOT NULL,
    "revoke_reason" "text" DEFAULT ''::"text" NOT NULL,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "updated_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    CONSTRAINT "certificate_issued_check" CHECK ((("status" = 'draft'::"text") OR (("number" IS NOT NULL) AND ("title" IS NOT NULL) AND ("body" IS NOT NULL) AND ("issued_on" IS NOT NULL) AND ("verification_code" IS NOT NULL) AND ("content_hash" IS NOT NULL) AND ("template_version_id" IS NOT NULL) AND ("issued_at" IS NOT NULL)))),
    CONSTRAINT "certificate_kind_check" CHECK (("kind" = ANY (ARRAY['enrolment'::"text", 'transfer'::"text", 'character'::"text", 'completion'::"text", 'letter'::"text"]))),
    CONSTRAINT "certificate_revoked_check" CHECK ((("status" <> 'revoked'::"text") OR (("revoked_at" IS NOT NULL) AND ("revoke_reason" <> ''::"text")))),
    CONSTRAINT "certificate_status_check" CHECK (("status" = ANY (ARRAY['draft'::"text", 'issued'::"text", 'revoked'::"text"])))
);


--
-- Name: certificate_counter; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."certificate_counter" (
    "workspace_id" "text" NOT NULL,
    "prefix" "text" NOT NULL,
    "year" integer NOT NULL,
    "last" integer DEFAULT 0 NOT NULL
);


--
-- Name: certificate_template; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."certificate_template" (
    "id" "text" CONSTRAINT "certificate_template_id_not_null1" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "kind" "text" NOT NULL,
    "name" "text" NOT NULL,
    "prefix" "text" NOT NULL,
    "current_version" integer DEFAULT 1 NOT NULL,
    "archived_at" timestamp without time zone,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "updated_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    CONSTRAINT "certificate_template_kind_check" CHECK (("kind" = ANY (ARRAY['enrolment'::"text", 'transfer'::"text", 'character'::"text", 'completion'::"text", 'letter'::"text"]))),
    CONSTRAINT "certificate_template_prefix_check" CHECK (("prefix" ~ '^[A-Z0-9]{1,8}$'::"text"))
);


--
-- Name: certificate_template_version; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."certificate_template_version" (
    "id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "template_id" "text" NOT NULL,
    "version" integer NOT NULL,
    "title" "text" NOT NULL,
    "body" "text" NOT NULL,
    "signatory_name" "text" DEFAULT ''::"text" NOT NULL,
    "signatory_title" "text" DEFAULT ''::"text" NOT NULL,
    "created_by_name" "text" NOT NULL,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL
);


--
-- Name: class_section; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."class_section" (
    "id" "text" NOT NULL,
    "class_id" "text" NOT NULL,
    "name" "text" NOT NULL,
    "class_teacher_id" "text",
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "updated_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "capacity" integer
);


--
-- Name: conversation; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."conversation" (
    "id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "student_id" "text" NOT NULL,
    "subject" "text" NOT NULL,
    "status" "text" DEFAULT 'open'::"text" NOT NULL,
    "started_by" "text" NOT NULL,
    "created_by_id" "text",
    "created_by_name" "text" DEFAULT ''::"text" NOT NULL,
    "last_message_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "last_preview" "text" DEFAULT ''::"text" NOT NULL,
    "last_side" "text" NOT NULL,
    "message_count" integer DEFAULT 0 NOT NULL,
    "closed_at" timestamp without time zone,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "updated_at" timestamp without time zone DEFAULT "now"() NOT NULL
);


--
-- Name: conversation_message; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."conversation_message" (
    "id" "text" NOT NULL,
    "conversation_id" "text" NOT NULL,
    "side" "text" NOT NULL,
    "author_user_id" "text" NOT NULL,
    "author_name" "text" DEFAULT ''::"text" NOT NULL,
    "body" "text" NOT NULL,
    "urgent" boolean DEFAULT false NOT NULL,
    "needs_acknowledgement" boolean DEFAULT false NOT NULL,
    "unreachable" integer DEFAULT 0 NOT NULL,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL
);


--
-- Name: conversation_reader; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."conversation_reader" (
    "conversation_id" "text" NOT NULL,
    "user_id" "text" NOT NULL,
    "read_at" timestamp without time zone DEFAULT "now"() NOT NULL
);


--
-- Name: conversation_staff; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."conversation_staff" (
    "conversation_id" "text" NOT NULL,
    "member_id" "text" NOT NULL
);


--
-- Name: data_export; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."data_export" (
    "id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "dataset" "text" NOT NULL,
    "row_count" integer NOT NULL,
    "checksum" "text" NOT NULL,
    "actor_id" "text",
    "actor_name" "text" DEFAULT ''::"text" NOT NULL,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL
);


--
-- Name: data_import; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."data_import" (
    "id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "kind" "text" NOT NULL,
    "checksum" "text" NOT NULL,
    "row_count" integer NOT NULL,
    "created" integer NOT NULL,
    "already_there" integer NOT NULL,
    "left_out" integer NOT NULL,
    "actor_id" "text",
    "actor_name" "text" DEFAULT ''::"text" NOT NULL,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL
);


--
-- Name: data_restore_check; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."data_restore_check" (
    "id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "dataset" "text" NOT NULL,
    "row_count" integer NOT NULL,
    "would_add" integer NOT NULL,
    "would_refuse" integer NOT NULL,
    "passed" boolean NOT NULL,
    "findings" "jsonb" DEFAULT '[]'::"jsonb" NOT NULL,
    "checksum" "text" NOT NULL,
    "actor_id" "text",
    "actor_name" "text" DEFAULT ''::"text" NOT NULL,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL
);


--
-- Name: exam; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."exam" (
    "id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "class_id" "text" NOT NULL,
    "name" "text" NOT NULL,
    "start_date" "date",
    "end_date" "date",
    "grade_scale" "text" DEFAULT 'letter'::"text" NOT NULL,
    "status" "text" DEFAULT 'draft'::"text" NOT NULL,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "updated_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "academic_year_id" "text" NOT NULL
);


--
-- Name: exam_mark; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."exam_mark" (
    "paper_id" "text" NOT NULL,
    "student_id" "text" NOT NULL,
    "marks" numeric(6,2),
    "absent" boolean DEFAULT false NOT NULL,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "updated_at" timestamp without time zone DEFAULT "now"() NOT NULL
);


--
-- Name: exam_paper; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."exam_paper" (
    "id" "text" NOT NULL,
    "exam_id" "text" NOT NULL,
    "subject_id" "text" NOT NULL,
    "max_marks" integer DEFAULT 100 NOT NULL,
    "pass_marks" integer DEFAULT 35 NOT NULL,
    "exam_date" "date",
    "position" integer DEFAULT 0 NOT NULL,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "updated_at" timestamp without time zone DEFAULT "now"() NOT NULL
);


--
-- Name: exam_student; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."exam_student" (
    "exam_id" "text" NOT NULL,
    "student_id" "text" NOT NULL
);


--
-- Name: fee_charge; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."fee_charge" (
    "id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "student_id" "text" NOT NULL,
    "fee_item_id" "text",
    "name" "text" NOT NULL,
    "amount" bigint NOT NULL,
    "discount" bigint DEFAULT 0 NOT NULL,
    "discount_note" "text" DEFAULT ''::"text" NOT NULL,
    "due_date" "date" NOT NULL,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "updated_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    CONSTRAINT "fee_charge_amount_check" CHECK (("amount" > 0)),
    CONSTRAINT "fee_charge_discount_check" CHECK ((("discount" >= 0) AND ("discount" <= "amount")))
);


--
-- Name: fee_item; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."fee_item" (
    "id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "class_id" "text",
    "name" "text" NOT NULL,
    "amount" bigint NOT NULL,
    "due_date" "date" NOT NULL,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "updated_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    CONSTRAINT "fee_item_amount_check" CHECK (("amount" > 0))
);


--
-- Name: fee_payment; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."fee_payment" (
    "id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "receipt_number" integer NOT NULL,
    "student_id" "text",
    "student_name" "text" NOT NULL,
    "admission_number" "text" DEFAULT ''::"text" NOT NULL,
    "class_name" "text" DEFAULT ''::"text" NOT NULL,
    "amount" bigint NOT NULL,
    "method" "text" NOT NULL,
    "reference" "text" DEFAULT ''::"text" NOT NULL,
    "note" "text" DEFAULT ''::"text" NOT NULL,
    "paid_on" "date" NOT NULL,
    "received_by_id" "text",
    "received_by_name" "text" DEFAULT ''::"text" NOT NULL,
    "voided_at" timestamp without time zone,
    "voided_by_name" "text" DEFAULT ''::"text" NOT NULL,
    "void_reason" "text" DEFAULT ''::"text" NOT NULL,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "updated_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "reconciled_at" timestamp without time zone,
    "reconciled_by_id" "text",
    "reconciled_by_name" "text" DEFAULT ''::"text" NOT NULL,
    "reconcile_reference" "text" DEFAULT ''::"text" NOT NULL,
    "client_request_id" "text",
    CONSTRAINT "fee_payment_amount_check" CHECK (("amount" > 0))
);


--
-- Name: fee_payment_line; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."fee_payment_line" (
    "id" "text" NOT NULL,
    "payment_id" "text" NOT NULL,
    "charge_id" "text",
    "description" "text" NOT NULL,
    "amount" bigint NOT NULL,
    "position" integer DEFAULT 0 NOT NULL,
    CONSTRAINT "fee_payment_line_amount_check" CHECK (("amount" > 0))
);


--
-- Name: fee_receipt_counter; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."fee_receipt_counter" (
    "workspace_id" "text" NOT NULL,
    "last" integer DEFAULT 0 NOT NULL
);


--
-- Name: fee_refund; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."fee_refund" (
    "id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "payment_id" "text" NOT NULL,
    "amount" bigint NOT NULL,
    "reason" "text" NOT NULL,
    "status" "text" DEFAULT 'pending'::"text" NOT NULL,
    "raised_by_id" "text",
    "raised_by_name" "text" DEFAULT ''::"text" NOT NULL,
    "raised_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "decided_by_id" "text",
    "decided_by_name" "text" DEFAULT ''::"text" NOT NULL,
    "decided_at" timestamp without time zone,
    "decision_note" "text" DEFAULT ''::"text" NOT NULL,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "updated_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    CONSTRAINT "fee_refund_amount_check" CHECK (("amount" > 0)),
    CONSTRAINT "fee_refund_decided_check" CHECK ((("status" = 'pending'::"text") = ("decided_at" IS NULL)))
);


--
-- Name: form; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."form" (
    "id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "name" "text" NOT NULL,
    "description" "text" DEFAULT ''::"text" NOT NULL,
    "kind" "text" DEFAULT 'form'::"text" NOT NULL,
    "status" "text" DEFAULT 'draft'::"text" NOT NULL,
    "purpose" "text" DEFAULT ''::"text" NOT NULL,
    "anonymous" boolean DEFAULT false NOT NULL,
    "allow_change" boolean DEFAULT true NOT NULL,
    "consent_text" "text" DEFAULT ''::"text" NOT NULL,
    "retention_days" integer DEFAULT 365 NOT NULL,
    "closes_on" "date",
    "questions" "jsonb" DEFAULT '[]'::"jsonb" NOT NULL,
    "all_classes" boolean DEFAULT true NOT NULL,
    "version" integer DEFAULT 0 NOT NULL,
    "consent_version" integer DEFAULT 0 NOT NULL,
    "unpublished_changes" boolean DEFAULT false NOT NULL,
    "published_at" timestamp without time zone,
    "closed_at" timestamp without time zone,
    "created_by_id" "text",
    "created_by_name" "text" DEFAULT ''::"text" NOT NULL,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "updated_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    CONSTRAINT "form_retention_range" CHECK ((("retention_days" >= 1) AND ("retention_days" <= 3650)))
);


--
-- Name: form_class; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."form_class" (
    "form_id" "text" NOT NULL,
    "class_id" "text" NOT NULL
);


--
-- Name: form_recipient; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."form_recipient" (
    "id" "text" NOT NULL,
    "form_id" "text" NOT NULL,
    "student_id" "text" NOT NULL,
    "responded_at" timestamp without time zone,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL
);


--
-- Name: form_response; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."form_response" (
    "id" "text" NOT NULL,
    "form_id" "text" NOT NULL,
    "version" integer NOT NULL,
    "recipient_id" "text",
    "student_id" "text",
    "answers" "jsonb" DEFAULT '{}'::"jsonb" NOT NULL,
    "consent" "text",
    "responded_by_user_id" "text",
    "responded_by_name" "text" DEFAULT ''::"text" NOT NULL,
    "submitted_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "expires_at" timestamp without time zone NOT NULL,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "updated_at" timestamp without time zone DEFAULT "now"() NOT NULL
);


--
-- Name: form_reviewer; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."form_reviewer" (
    "form_id" "text" NOT NULL,
    "member_id" "text" NOT NULL
);


--
-- Name: form_version; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."form_version" (
    "id" "text" NOT NULL,
    "form_id" "text" NOT NULL,
    "number" integer NOT NULL,
    "name" "text" NOT NULL,
    "description" "text" DEFAULT ''::"text" NOT NULL,
    "purpose" "text" DEFAULT ''::"text" NOT NULL,
    "consent_text" "text" DEFAULT ''::"text" NOT NULL,
    "retention_days" integer NOT NULL,
    "questions" "jsonb" NOT NULL,
    "published_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "published_by_name" "text" DEFAULT ''::"text" NOT NULL
);


--
-- Name: gate_appointment; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."gate_appointment" (
    "id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "visitor_name" "text" NOT NULL,
    "visitor_phone" "text" DEFAULT ''::"text" NOT NULL,
    "organisation" "text" DEFAULT ''::"text" NOT NULL,
    "purpose" "text" DEFAULT ''::"text" NOT NULL,
    "host_name" "text" DEFAULT ''::"text" NOT NULL,
    "expected_on" "date" NOT NULL,
    "expected_from" time without time zone,
    "expected_until" time without time zone,
    "pass_hash" "text" NOT NULL,
    "pass_tail" "text" NOT NULL,
    "status" "text" DEFAULT 'expected'::"text" NOT NULL,
    "used_at" timestamp without time zone,
    "actor_id" "text",
    "actor_name" "text" DEFAULT ''::"text" NOT NULL,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "updated_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    CONSTRAINT "gate_appointment_status_check" CHECK (("status" = ANY (ARRAY['expected'::"text", 'used'::"text", 'cancelled'::"text"]))),
    CONSTRAINT "gate_appointment_times_check" CHECK ((("expected_from" IS NULL) OR ("expected_until" IS NULL) OR ("expected_until" > "expected_from")))
);


--
-- Name: gate_event; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."gate_event" (
    "id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "at" timestamp without time zone NOT NULL,
    "kind" "text" NOT NULL,
    "summary" "text" NOT NULL,
    "student_id" "text",
    "actor_id" "text",
    "actor_name" "text" DEFAULT ''::"text" NOT NULL,
    "seq" bigint NOT NULL
);


--
-- Name: gate_event_seq_seq; Type: SEQUENCE; Schema: public; Owner: -
--

ALTER TABLE "public"."gate_event" ALTER COLUMN "seq" ADD GENERATED ALWAYS AS IDENTITY (
    SEQUENCE NAME "public"."gate_event_seq_seq"
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1
);


--
-- Name: gate_pickup_permission; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."gate_pickup_permission" (
    "id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "student_id" "text" NOT NULL,
    "guardian_id" "text",
    "effect" "text" NOT NULL,
    "person_name" "text" NOT NULL,
    "relation" "text" DEFAULT ''::"text" NOT NULL,
    "phone" "text" DEFAULT ''::"text" NOT NULL,
    "id_hint" "text" DEFAULT ''::"text" NOT NULL,
    "note" "text" DEFAULT ''::"text" NOT NULL,
    "valid_from" "date",
    "valid_until" "date",
    "weekdays" integer,
    "from_time" time without time zone,
    "until_time" time without time zone,
    "revoked_at" timestamp without time zone,
    "revoked_by" "text",
    "revoked_note" "text" DEFAULT ''::"text" NOT NULL,
    "actor_id" "text",
    "actor_name" "text" DEFAULT ''::"text" NOT NULL,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "updated_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    CONSTRAINT "gate_pickup_permission_days_check" CHECK ((("valid_from" IS NULL) OR ("valid_until" IS NULL) OR ("valid_until" >= "valid_from"))),
    CONSTRAINT "gate_pickup_permission_effect_check" CHECK (("effect" = ANY (ARRAY['allow'::"text", 'deny'::"text"]))),
    CONSTRAINT "gate_pickup_permission_times_check" CHECK ((("from_time" IS NULL) OR ("until_time" IS NULL) OR ("until_time" > "from_time"))),
    CONSTRAINT "gate_pickup_permission_weekdays_check" CHECK ((("weekdays" IS NULL) OR (("weekdays" >= 1) AND ("weekdays" <= 127))))
);


--
-- Name: gate_release; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."gate_release" (
    "id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "student_id" "text" NOT NULL,
    "permission_id" "text",
    "day" "date" NOT NULL,
    "released_to" "text" NOT NULL,
    "relation" "text" DEFAULT ''::"text" NOT NULL,
    "outcome" "text" NOT NULL,
    "reason" "text",
    "id_checked" boolean DEFAULT false NOT NULL,
    "id_note" "text" DEFAULT ''::"text" NOT NULL,
    "at" timestamp without time zone NOT NULL,
    "returned_at" timestamp without time zone,
    "resolved_at" timestamp without time zone,
    "resolved_by" "text",
    "resolved_by_name" "text" DEFAULT ''::"text" NOT NULL,
    "resolution_note" "text" DEFAULT ''::"text" NOT NULL,
    "actor_id" "text",
    "actor_name" "text" DEFAULT ''::"text" NOT NULL,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "updated_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "seq" bigint NOT NULL,
    CONSTRAINT "gate_release_held_check" CHECK ((("outcome" <> 'held'::"text") OR (("reason" IS NOT NULL) AND ("resolved_at" IS NULL)))),
    CONSTRAINT "gate_release_outcome_check" CHECK (("outcome" = ANY (ARRAY['released'::"text", 'held'::"text", 'refused'::"text"])))
);


--
-- Name: gate_release_seq_seq; Type: SEQUENCE; Schema: public; Owner: -
--

ALTER TABLE "public"."gate_release" ALTER COLUMN "seq" ADD GENERATED ALWAYS AS IDENTITY (
    SEQUENCE NAME "public"."gate_release_seq_seq"
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1
);


--
-- Name: gate_visit; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."gate_visit" (
    "id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "appointment_id" "text",
    "visitor_name" "text" NOT NULL,
    "visitor_phone" "text" DEFAULT ''::"text" NOT NULL,
    "organisation" "text" DEFAULT ''::"text" NOT NULL,
    "purpose" "text" DEFAULT ''::"text" NOT NULL,
    "host_name" "text" DEFAULT ''::"text" NOT NULL,
    "badge_no" "text" DEFAULT ''::"text" NOT NULL,
    "id_seen" "text" DEFAULT ''::"text" NOT NULL,
    "notes" "text" DEFAULT ''::"text" NOT NULL,
    "arrived_at" timestamp without time zone NOT NULL,
    "left_at" timestamp without time zone,
    "arrived_by" "text" DEFAULT ''::"text" NOT NULL,
    "left_by" "text" DEFAULT ''::"text" NOT NULL,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "updated_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    CONSTRAINT "gate_visit_times_check" CHECK ((("left_at" IS NULL) OR ("left_at" >= "arrived_at")))
);


--
-- Name: guardian; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."guardian" (
    "id" "text" NOT NULL,
    "student_id" "text" NOT NULL,
    "name" "text" NOT NULL,
    "relation" "text" DEFAULT 'guardian'::"text" NOT NULL,
    "phone" "text" DEFAULT ''::"text" NOT NULL,
    "email" "text" DEFAULT ''::"text" NOT NULL,
    "is_primary" boolean DEFAULT false NOT NULL,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "updated_at" timestamp without time zone DEFAULT "now"() NOT NULL
);


--
-- Name: homework_assignment; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."homework_assignment" (
    "id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "class_id" "text" NOT NULL,
    "section_id" "text",
    "subject_id" "text" NOT NULL,
    "title" "text" NOT NULL,
    "instructions" "text" DEFAULT ''::"text" NOT NULL,
    "due_on" "date" NOT NULL,
    "assigned_by_id" "text",
    "assigned_by_name" "text" NOT NULL,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "updated_at" timestamp without time zone DEFAULT "now"() NOT NULL
);


--
-- Name: homework_submission; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."homework_submission" (
    "id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "assignment_id" "text" NOT NULL,
    "student_id" "text" NOT NULL,
    "state" "text" DEFAULT 'assigned'::"text" NOT NULL,
    "turn" integer DEFAULT 0 NOT NULL,
    "handed_on" "date",
    "note" "text" DEFAULT ''::"text" NOT NULL,
    "feedback" "text" DEFAULT ''::"text" NOT NULL,
    "returned_at" timestamp without time zone,
    "returned_by_id" "text",
    "returned_by_name" "text" DEFAULT ''::"text" NOT NULL,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "updated_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    CONSTRAINT "homework_submission_handed_check" CHECK ((("state" = ANY (ARRAY['submitted'::"text", 'returned'::"text"])) = ("handed_on" IS NOT NULL))),
    CONSTRAINT "homework_submission_returned_check" CHECK ((("state" <> 'returned'::"text") OR (("returned_at" IS NOT NULL) AND ("returned_by_name" <> ''::"text")))),
    CONSTRAINT "homework_submission_state_check" CHECK (("state" = ANY (ARRAY['assigned'::"text", 'submitted'::"text", 'returned'::"text", 'excused'::"text"]))),
    CONSTRAINT "homework_submission_turn_check" CHECK (("turn" >= 0))
);


--
-- Name: hostel_allocation; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."hostel_allocation" (
    "id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "bed_id" "text" NOT NULL,
    "student_id" "text" NOT NULL,
    "started_on" "date" NOT NULL,
    "ended_on" "date",
    "recorded_by" "text" DEFAULT ''::"text" NOT NULL,
    "ended_by" "text" DEFAULT ''::"text" NOT NULL,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "updated_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    CONSTRAINT "hostel_allocation_dates_check" CHECK ((("ended_on" IS NULL) OR ("ended_on" >= "started_on")))
);


--
-- Name: hostel_bed; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."hostel_bed" (
    "id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "room_id" "text" NOT NULL,
    "label" "text" NOT NULL,
    "active" boolean DEFAULT true NOT NULL,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "updated_at" timestamp without time zone DEFAULT "now"() NOT NULL
);


--
-- Name: hostel_building; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."hostel_building" (
    "id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "name" "text" NOT NULL,
    "code" "text" NOT NULL,
    "warden_name" "text" DEFAULT ''::"text" NOT NULL,
    "warden_phone" "text" DEFAULT ''::"text" NOT NULL,
    "active" boolean DEFAULT true NOT NULL,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "updated_at" timestamp without time zone DEFAULT "now"() NOT NULL
);


--
-- Name: hostel_leave; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."hostel_leave" (
    "id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "student_id" "text" NOT NULL,
    "leaves_on" "date" NOT NULL,
    "returns_on" "date" NOT NULL,
    "reason" "text" DEFAULT ''::"text" NOT NULL,
    "collected_by" "text" DEFAULT ''::"text" NOT NULL,
    "status" "text" DEFAULT 'requested'::"text" NOT NULL,
    "requested_by" "text" DEFAULT ''::"text" NOT NULL,
    "decided_by" "text",
    "decided_at" timestamp without time zone,
    "decision_note" "text" DEFAULT ''::"text" NOT NULL,
    "cancelled_by" "text",
    "cancelled_at" timestamp without time zone,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "updated_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    CONSTRAINT "hostel_leave_dates_check" CHECK (("returns_on" > "leaves_on")),
    CONSTRAINT "hostel_leave_status_check" CHECK (("status" = ANY (ARRAY['requested'::"text", 'approved'::"text", 'rejected'::"text", 'cancelled'::"text"])))
);


--
-- Name: hostel_roll_call; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."hostel_roll_call" (
    "id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "student_id" "text" NOT NULL,
    "night" "date" NOT NULL,
    "status" "text" NOT NULL,
    "note" "text" DEFAULT ''::"text" NOT NULL,
    "recorded_by" "text" DEFAULT ''::"text" NOT NULL,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "updated_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    CONSTRAINT "hostel_roll_call_status_check" CHECK (("status" = ANY (ARRAY['present'::"text", 'absent'::"text"])))
);


--
-- Name: hostel_room; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."hostel_room" (
    "id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "building_id" "text" NOT NULL,
    "label" "text" NOT NULL,
    "floor" integer DEFAULT 0 NOT NULL,
    "active" boolean DEFAULT true NOT NULL,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "updated_at" timestamp without time zone DEFAULT "now"() NOT NULL
);


--
-- Name: integration_audit; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."integration_audit" (
    "id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "subject" "text" NOT NULL,
    "subject_id" "text" NOT NULL,
    "subject_name" "text" NOT NULL,
    "action" "text" NOT NULL,
    "detail" "text" DEFAULT ''::"text" NOT NULL,
    "actor_id" "text",
    "actor_name" "text" DEFAULT ''::"text" NOT NULL,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL
);


--
-- Name: integration_client; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."integration_client" (
    "id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "name" "text" NOT NULL,
    "description" "text" DEFAULT ''::"text" NOT NULL,
    "scopes" "jsonb" DEFAULT '[]'::"jsonb" NOT NULL,
    "key_prefix" "text" NOT NULL,
    "key_hash" "text" NOT NULL,
    "previous_key_hash" "text",
    "previous_key_until" timestamp without time zone,
    "owner_id" "text",
    "expires_on" "date",
    "last_used_at" timestamp without time zone,
    "rotated_at" timestamp without time zone,
    "revoked_at" timestamp without time zone,
    "created_by_id" "text",
    "created_by_name" "text" DEFAULT ''::"text" NOT NULL,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "updated_at" timestamp without time zone DEFAULT "now"() NOT NULL
);


--
-- Name: integration_delivery; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."integration_delivery" (
    "id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "webhook_id" "text" NOT NULL,
    "event_id" "text" NOT NULL,
    "type" "text" NOT NULL,
    "payload" "jsonb" NOT NULL,
    "status" "text" DEFAULT 'pending'::"text" NOT NULL,
    "attempts" integer DEFAULT 0 NOT NULL,
    "log" "jsonb" DEFAULT '[]'::"jsonb" NOT NULL,
    "response_status" integer,
    "error" "text" DEFAULT ''::"text" NOT NULL,
    "next_attempt_at" timestamp without time zone,
    "resend_of" "text",
    "delivered_at" timestamp without time zone,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL
);


--
-- Name: integration_webhook; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."integration_webhook" (
    "id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "name" "text" NOT NULL,
    "url" "text" NOT NULL,
    "events" "jsonb" DEFAULT '[]'::"jsonb" NOT NULL,
    "status" "text" DEFAULT 'active'::"text" NOT NULL,
    "paused_reason" "text" DEFAULT ''::"text" NOT NULL,
    "secret" "text" NOT NULL,
    "secret_hint" "text" NOT NULL,
    "previous_secret" "text",
    "previous_secret_until" timestamp without time zone,
    "secret_rotated_at" timestamp without time zone,
    "consecutive_failures" integer DEFAULT 0 NOT NULL,
    "owner_id" "text",
    "created_by_id" "text",
    "created_by_name" "text" DEFAULT ''::"text" NOT NULL,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "updated_at" timestamp without time zone DEFAULT "now"() NOT NULL
);


--
-- Name: leave_entitlement; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."leave_entitlement" (
    "id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "staff_id" "text" NOT NULL,
    "type_id" "text" NOT NULL,
    "year" integer NOT NULL,
    "days" integer NOT NULL,
    "actor_id" "text",
    "actor_name" "text" DEFAULT ''::"text" NOT NULL,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "updated_at" timestamp without time zone DEFAULT "now"() NOT NULL
);


--
-- Name: leave_request; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."leave_request" (
    "id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "staff_id" "text" NOT NULL,
    "type_id" "text" NOT NULL,
    "from_date" "date" NOT NULL,
    "to_date" "date" NOT NULL,
    "days" integer NOT NULL,
    "reason" "text" DEFAULT ''::"text" NOT NULL,
    "status" "text" DEFAULT 'pending'::"text" NOT NULL,
    "requested_by_id" "text",
    "requested_by_name" "text" DEFAULT ''::"text" NOT NULL,
    "decided_by_id" "text",
    "decided_by_name" "text" DEFAULT ''::"text" NOT NULL,
    "decided_at" timestamp without time zone,
    "decision_note" "text" DEFAULT ''::"text" NOT NULL,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "updated_at" timestamp without time zone DEFAULT "now"() NOT NULL
);


--
-- Name: leave_type; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."leave_type" (
    "id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "name" "text" NOT NULL,
    "paid" boolean DEFAULT true NOT NULL,
    "days_per_year" integer DEFAULT 0 NOT NULL,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "updated_at" timestamp without time zone DEFAULT "now"() NOT NULL
);


--
-- Name: library_book; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."library_book" (
    "id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "title" "text" NOT NULL,
    "author" "text" DEFAULT ''::"text" NOT NULL,
    "isbn" "text" DEFAULT ''::"text" NOT NULL,
    "category" "text" DEFAULT 'fiction'::"text" NOT NULL,
    "copies_total" integer DEFAULT 1 NOT NULL,
    "copies_available" integer DEFAULT 1 NOT NULL,
    "position" integer DEFAULT 0 NOT NULL,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "updated_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    CONSTRAINT "library_book_available_check" CHECK ((("copies_available" >= 0) AND ("copies_available" <= "copies_total"))),
    CONSTRAINT "library_book_copies_check" CHECK (("copies_total" > 0))
);


--
-- Name: library_loan; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."library_loan" (
    "id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "book_id" "text" NOT NULL,
    "student_id" "text",
    "issued_on" "date" NOT NULL,
    "due_on" "date" NOT NULL,
    "returned_on" "date",
    "fine_amount" bigint DEFAULT 0 NOT NULL,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "updated_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "staff_id" "text",
    "renewals" integer DEFAULT 0 NOT NULL,
    "fine_charge_id" "text",
    CONSTRAINT "library_loan_borrower_check" CHECK (("num_nonnulls"("student_id", "staff_id") = 1)),
    CONSTRAINT "library_loan_fine_check" CHECK (("fine_amount" >= 0))
);


--
-- Name: library_rule; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."library_rule" (
    "workspace_id" "text" NOT NULL,
    "loan_days" integer NOT NULL,
    "fine_per_day" bigint NOT NULL,
    "max_loans" integer NOT NULL,
    "max_renewals" integer NOT NULL,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "updated_at" timestamp without time zone DEFAULT "now"() NOT NULL
);


--
-- Name: message_delivery; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."message_delivery" (
    "id" "text" NOT NULL,
    "message_id" "text" NOT NULL,
    "recipient_user_id" "text" NOT NULL,
    "recipient_name" "text" DEFAULT ''::"text" NOT NULL,
    "channel" "text" NOT NULL,
    "provider_id" "text" DEFAULT ''::"text" NOT NULL,
    "sent_at" timestamp without time zone,
    "accepted_at" timestamp without time zone,
    "delivered_at" timestamp without time zone,
    "read_at" timestamp without time zone,
    "acknowledged_at" timestamp without time zone,
    "failed_at" timestamp without time zone,
    "failure" "text" DEFAULT ''::"text" NOT NULL,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL
);


--
-- Name: notice; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."notice" (
    "id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "title" "text" NOT NULL,
    "body" "text" DEFAULT ''::"text" NOT NULL,
    "audience" "text" DEFAULT 'all'::"text" NOT NULL,
    "all_classes" boolean DEFAULT true NOT NULL,
    "pinned" boolean DEFAULT false NOT NULL,
    "published_at" timestamp without time zone,
    "expires_on" "date",
    "created_by_id" "text",
    "created_by_name" "text" DEFAULT ''::"text" NOT NULL,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "updated_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "require_acknowledgement" boolean DEFAULT false NOT NULL,
    "revision" integer DEFAULT 1 NOT NULL,
    "reminded_at" timestamp without time zone
);


--
-- Name: notice_class; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."notice_class" (
    "notice_id" "text" NOT NULL,
    "class_id" "text" NOT NULL
);


--
-- Name: notice_receipt; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."notice_receipt" (
    "notice_id" "text" NOT NULL,
    "user_id" "text" NOT NULL,
    "user_name" "text" DEFAULT ''::"text" NOT NULL,
    "kind" "text" NOT NULL,
    "read_at" timestamp without time zone,
    "read_revision" integer,
    "acknowledged_at" timestamp without time zone,
    "acknowledged_revision" integer
);


--
-- Name: paper_blueprint; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."paper_blueprint" (
    "id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "subject_id" "text" NOT NULL,
    "name" "text" NOT NULL,
    "rules" "jsonb" DEFAULT '[]'::"jsonb" NOT NULL,
    "status" "text" DEFAULT 'draft'::"text" NOT NULL,
    "created_by_id" "text",
    "created_by_name" "text" NOT NULL,
    "approved_by_id" "text",
    "approved_by_name" "text" DEFAULT ''::"text" NOT NULL,
    "approved_at" timestamp without time zone,
    "self_approved" boolean DEFAULT false NOT NULL,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "updated_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    CONSTRAINT "paper_blueprint_status_check" CHECK (("status" = ANY (ARRAY['draft'::"text", 'approved'::"text", 'retired'::"text"])))
);


--
-- Name: paper_draw; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."paper_draw" (
    "id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "blueprint_id" "text" NOT NULL,
    "name" "text" NOT NULL,
    "seed" "text" NOT NULL,
    "exam_paper_id" "text",
    "created_by_id" "text",
    "created_by_name" "text" NOT NULL,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL
);


--
-- Name: paper_draw_question; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."paper_draw_question" (
    "draw_id" "text" NOT NULL,
    "position" integer NOT NULL,
    "question_version_id" "text" NOT NULL,
    "marks" integer NOT NULL
);


--
-- Name: passkey; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."passkey" (
    "id" "text" NOT NULL,
    "name" "text",
    "public_key" "text" NOT NULL,
    "user_id" "text" NOT NULL,
    "credential_id" "text" NOT NULL,
    "counter" integer NOT NULL,
    "device_type" "text" NOT NULL,
    "backed_up" boolean NOT NULL,
    "transports" "text",
    "created_at" timestamp without time zone,
    "aaguid" "text"
);


--
-- Name: pay_run; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."pay_run" (
    "id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "year" integer NOT NULL,
    "month" integer NOT NULL,
    "status" "text" DEFAULT 'draft'::"text" NOT NULL,
    "prepared_by_id" "text",
    "prepared_by_name" "text" DEFAULT ''::"text" NOT NULL,
    "prepared_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "reviewed_by_id" "text",
    "reviewed_by_name" "text" DEFAULT ''::"text" NOT NULL,
    "reviewed_at" timestamp without time zone,
    "approved_by_id" "text",
    "approved_by_name" "text" DEFAULT ''::"text" NOT NULL,
    "approved_at" timestamp without time zone,
    "posted_by_id" "text",
    "posted_by_name" "text" DEFAULT ''::"text" NOT NULL,
    "posted_at" timestamp without time zone,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "updated_at" timestamp without time zone DEFAULT "now"() NOT NULL
);


--
-- Name: payslip; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."payslip" (
    "id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "run_id" "text" NOT NULL,
    "staff_id" "text" NOT NULL,
    "gross" integer NOT NULL,
    "deductions" integer NOT NULL,
    "net" integer NOT NULL,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "updated_at" timestamp without time zone DEFAULT "now"() NOT NULL
);


--
-- Name: payslip_line; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."payslip_line" (
    "id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "slip_id" "text" NOT NULL,
    "kind" "text" NOT NULL,
    "label" "text" NOT NULL,
    "amount" integer NOT NULL,
    "added_by_id" "text",
    "added_by_name" "text" DEFAULT ''::"text" NOT NULL,
    "claim_id" "text"
);


--
-- Name: period; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."period" (
    "id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "name" "text" NOT NULL,
    "start_time" "text" NOT NULL,
    "end_time" "text" NOT NULL,
    "is_break" boolean DEFAULT false NOT NULL,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "updated_at" timestamp without time zone DEFAULT "now"() NOT NULL
);


--
-- Name: question; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."question" (
    "id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "subject_id" "text" NOT NULL,
    "status" "text" DEFAULT 'active'::"text" NOT NULL,
    "approved_version" integer,
    "created_by_id" "text",
    "created_by_name" "text" NOT NULL,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "updated_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    CONSTRAINT "question_status_check" CHECK (("status" = ANY (ARRAY['active'::"text", 'retired'::"text"])))
);


--
-- Name: question_event; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."question_event" (
    "id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "question_id" "text" NOT NULL,
    "version" integer NOT NULL,
    "kind" "text" NOT NULL,
    "note" "text" DEFAULT ''::"text" NOT NULL,
    "actor_id" "text",
    "actor_name" "text" DEFAULT ''::"text" NOT NULL,
    "at" timestamp without time zone DEFAULT "now"() NOT NULL
);


--
-- Name: question_version; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."question_version" (
    "id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "question_id" "text" NOT NULL,
    "version" integer NOT NULL,
    "status" "text" DEFAULT 'draft'::"text" NOT NULL,
    "stem" "text" DEFAULT ''::"text" NOT NULL,
    "explanation" "text" DEFAULT ''::"text" NOT NULL,
    "difficulty" "text" DEFAULT 'medium'::"text" NOT NULL,
    "tags" "text"[] DEFAULT '{}'::"text"[] NOT NULL,
    "marks" integer DEFAULT 1 NOT NULL,
    "options" "jsonb" DEFAULT '[]'::"jsonb" NOT NULL,
    "created_by_id" "text",
    "created_by_name" "text" NOT NULL,
    "submitted_by_id" "text",
    "submitted_by_name" "text" DEFAULT ''::"text" NOT NULL,
    "submitted_at" timestamp without time zone,
    "reviewed_by_id" "text",
    "reviewed_by_name" "text" DEFAULT ''::"text" NOT NULL,
    "reviewed_at" timestamp without time zone,
    "review_note" "text" DEFAULT ''::"text" NOT NULL,
    "self_approved" boolean DEFAULT false NOT NULL,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "updated_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    CONSTRAINT "question_version_difficulty_check" CHECK (("difficulty" = ANY (ARRAY['easy'::"text", 'medium'::"text", 'hard'::"text"]))),
    CONSTRAINT "question_version_marks_check" CHECK ((("marks" >= 1) AND ("marks" <= 20))),
    CONSTRAINT "question_version_status_check" CHECK (("status" = ANY (ARRAY['draft'::"text", 'in-review'::"text", 'approved'::"text", 'superseded'::"text"])))
);


--
-- Name: rate_limit; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."rate_limit" (
    "id" "text" NOT NULL,
    "key" "text" NOT NULL,
    "count" integer NOT NULL,
    "last_request" bigint NOT NULL
);


--
-- Name: record_activity; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."record_activity" (
    "id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "target_type" "text" NOT NULL,
    "target_id" "text" NOT NULL,
    "kind" "text" NOT NULL,
    "summary" "text" NOT NULL,
    "details" "jsonb" DEFAULT '{}'::"jsonb" NOT NULL,
    "actor_id" "text",
    "actor_name" "text" DEFAULT ''::"text" NOT NULL,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL
);


--
-- Name: record_file; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."record_file" (
    "id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "target_type" "text" NOT NULL,
    "target_id" "text" NOT NULL,
    "name" "text" NOT NULL,
    "content_type" "text" NOT NULL,
    "size" integer NOT NULL,
    "storage_key" "text" NOT NULL,
    "created_by_id" "text",
    "created_by_name" "text" DEFAULT ''::"text" NOT NULL,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL
);


--
-- Name: record_meeting; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."record_meeting" (
    "id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "target_type" "text" NOT NULL,
    "target_id" "text" NOT NULL,
    "title" "text" NOT NULL,
    "held_on" "date" NOT NULL,
    "start_time" "text" NOT NULL,
    "end_time" "text" NOT NULL,
    "location" "text" DEFAULT ''::"text" NOT NULL,
    "status" "text" DEFAULT 'scheduled'::"text" NOT NULL,
    "notes" "text" DEFAULT ''::"text" NOT NULL,
    "attendees" "jsonb" DEFAULT '[]'::"jsonb" NOT NULL,
    "created_by_id" "text",
    "created_by_name" "text" DEFAULT ''::"text" NOT NULL,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "updated_at" timestamp without time zone DEFAULT "now"() NOT NULL
);


--
-- Name: record_note; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."record_note" (
    "id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "target_type" "text" NOT NULL,
    "target_id" "text" NOT NULL,
    "title" "text" DEFAULT ''::"text" NOT NULL,
    "body" "text" DEFAULT ''::"text" NOT NULL,
    "created_by_id" "text",
    "created_by_name" "text" DEFAULT ''::"text" NOT NULL,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "updated_at" timestamp without time zone DEFAULT "now"() NOT NULL
);


--
-- Name: record_task; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."record_task" (
    "id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "target_type" "text" NOT NULL,
    "target_id" "text" NOT NULL,
    "title" "text" NOT NULL,
    "body" "text" DEFAULT ''::"text" NOT NULL,
    "status" "text" DEFAULT 'todo'::"text" NOT NULL,
    "due_on" "date",
    "assignee_id" "text",
    "assignee_name" "text" DEFAULT ''::"text" NOT NULL,
    "completed_at" timestamp without time zone,
    "created_by_id" "text",
    "created_by_name" "text" DEFAULT ''::"text" NOT NULL,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "updated_at" timestamp without time zone DEFAULT "now"() NOT NULL
);


--
-- Name: reimbursement; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."reimbursement" (
    "id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "staff_id" "text" NOT NULL,
    "date" "date" NOT NULL,
    "label" "text" NOT NULL,
    "amount" integer NOT NULL,
    "status" "text" DEFAULT 'pending'::"text" NOT NULL,
    "requested_by_id" "text",
    "requested_by_name" "text" DEFAULT ''::"text" NOT NULL,
    "decided_by_id" "text",
    "decided_by_name" "text" DEFAULT ''::"text" NOT NULL,
    "decided_at" timestamp without time zone,
    "decision_note" "text" DEFAULT ''::"text" NOT NULL,
    "paid_through_run_id" "text",
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "updated_at" timestamp without time zone DEFAULT "now"() NOT NULL
);


--
-- Name: report_release; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."report_release" (
    "id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "class_id" "text" NOT NULL,
    "academic_year_id" "text" NOT NULL,
    "period_id" "text",
    "released_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "released_by_name" "text" DEFAULT ''::"text" NOT NULL
);


--
-- Name: report_remark; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."report_remark" (
    "id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "academic_year_id" "text" NOT NULL,
    "period_id" "text",
    "student_id" "text" NOT NULL,
    "teacher_remark" "text" DEFAULT ''::"text" NOT NULL,
    "principal_remark" "text" DEFAULT ''::"text" NOT NULL,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "updated_at" timestamp without time zone DEFAULT "now"() NOT NULL
);


--
-- Name: salary_component; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."salary_component" (
    "id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "structure_id" "text" NOT NULL,
    "kind" "text" NOT NULL,
    "label" "text" NOT NULL,
    "amount" integer NOT NULL
);


--
-- Name: salary_structure; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."salary_structure" (
    "id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "staff_id" "text" NOT NULL,
    "effective_from" "date" NOT NULL,
    "basic_amount" integer NOT NULL,
    "bank_name" "text" DEFAULT ''::"text" NOT NULL,
    "bank_account" "text" DEFAULT ''::"text" NOT NULL,
    "actor_id" "text",
    "actor_name" "text" DEFAULT ''::"text" NOT NULL,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "updated_at" timestamp without time zone DEFAULT "now"() NOT NULL
);


--
-- Name: scholarship_adjustment; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."scholarship_adjustment" (
    "id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "award_id" "text" NOT NULL,
    "charge_id" "text",
    "charge_name" "text" NOT NULL,
    "charge_due_date" "date" NOT NULL,
    "amount" bigint NOT NULL,
    "applied_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "reversed_at" timestamp without time zone,
    "reversed_for" "text" DEFAULT ''::"text" NOT NULL,
    CONSTRAINT "scholarship_adjustment_amount_check" CHECK (("amount" > 0))
);


--
-- Name: scholarship_award; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."scholarship_award" (
    "id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "scheme_id" "text" NOT NULL,
    "student_id" "text" NOT NULL,
    "status" "text" DEFAULT 'pending'::"text" NOT NULL,
    "statement" "text" DEFAULT ''::"text" NOT NULL,
    "raised_by_id" "text",
    "raised_by_name" "text" DEFAULT ''::"text" NOT NULL,
    "decided_by_id" "text",
    "decided_by_name" "text" DEFAULT ''::"text" NOT NULL,
    "decided_at" timestamp without time zone,
    "decision_note" "text" DEFAULT ''::"text" NOT NULL,
    "revoked_by_id" "text",
    "revoked_by_name" "text" DEFAULT ''::"text" NOT NULL,
    "revoked_at" timestamp without time zone,
    "revoke_reason" "text" DEFAULT ''::"text" NOT NULL,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "updated_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    CONSTRAINT "scholarship_award_status_check" CHECK (("status" = ANY (ARRAY['pending'::"text", 'approved'::"text", 'rejected'::"text", 'revoked'::"text"])))
);


--
-- Name: scholarship_scheme; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."scholarship_scheme" (
    "id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "name" "text" NOT NULL,
    "description" "text" DEFAULT ''::"text" NOT NULL,
    "funder" "text" DEFAULT ''::"text" NOT NULL,
    "eligibility" "text" DEFAULT ''::"text" NOT NULL,
    "kind" "text" NOT NULL,
    "value" bigint NOT NULL,
    "charge_names" "text"[] DEFAULT '{}'::"text"[] NOT NULL,
    "valid_from" "date" NOT NULL,
    "valid_to" "date" NOT NULL,
    "budget" bigint,
    "seats" integer,
    "status" "text" DEFAULT 'open'::"text" NOT NULL,
    "created_by_id" "text",
    "created_by_name" "text" DEFAULT ''::"text" NOT NULL,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "updated_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    CONSTRAINT "scholarship_scheme_budget_check" CHECK ((("budget" IS NULL) OR ("budget" > 0))),
    CONSTRAINT "scholarship_scheme_kind_check" CHECK (("kind" = ANY (ARRAY['percent'::"text", 'fixed'::"text"]))),
    CONSTRAINT "scholarship_scheme_seats_check" CHECK ((("seats" IS NULL) OR ("seats" > 0))),
    CONSTRAINT "scholarship_scheme_status_check" CHECK (("status" = ANY (ARRAY['open'::"text", 'closed'::"text"]))),
    CONSTRAINT "scholarship_scheme_value_check" CHECK ((("value" > 0) AND (("kind" = 'fixed'::"text") OR ("value" <= 10000)))),
    CONSTRAINT "scholarship_scheme_window_check" CHECK (("valid_from" <= "valid_to"))
);


--
-- Name: school_class; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."school_class" (
    "id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "name" "text" NOT NULL,
    "position" integer DEFAULT 0 NOT NULL,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "updated_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "stage" "text"
);


--
-- Name: security_event; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."security_event" (
    "id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "kind" "text" NOT NULL,
    "summary" "text" NOT NULL,
    "details" "jsonb" DEFAULT '{}'::"jsonb" NOT NULL,
    "actor_id" "text",
    "actor_name" "text" DEFAULT ''::"text" NOT NULL,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL
);


--
-- Name: service_request; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."service_request" (
    "id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "number" integer NOT NULL,
    "type" "text" NOT NULL,
    "subject" "text" NOT NULL,
    "details" "text" DEFAULT ''::"text" NOT NULL,
    "status" "text" DEFAULT 'open'::"text" NOT NULL,
    "priority" "text" DEFAULT 'normal'::"text" NOT NULL,
    "channel" "text" DEFAULT 'desk'::"text" NOT NULL,
    "student_id" "text",
    "from_date" "date",
    "to_date" "date",
    "raised_by_kind" "text" NOT NULL,
    "raised_by_member_id" "text",
    "raised_by_user_id" "text",
    "raised_by_name" "text" NOT NULL,
    "assignee_id" "text",
    "assignee_name" "text" DEFAULT ''::"text" NOT NULL,
    "due_on" "date" NOT NULL,
    "escalated_at" timestamp without time zone,
    "decided_at" timestamp without time zone,
    "decided_by_name" "text" DEFAULT ''::"text" NOT NULL,
    "decision_note" "text" DEFAULT ''::"text" NOT NULL,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "updated_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    CONSTRAINT "service_request_channel_check" CHECK (("channel" = ANY (ARRAY['desk'::"text", 'portal'::"text", 'phone'::"text", 'email'::"text"]))),
    CONSTRAINT "service_request_dates_check" CHECK (((("from_date" IS NULL) AND ("to_date" IS NULL)) OR (("from_date" IS NOT NULL) AND ("to_date" IS NOT NULL) AND ("to_date" >= "from_date")))),
    CONSTRAINT "service_request_priority_check" CHECK (("priority" = ANY (ARRAY['normal'::"text", 'urgent'::"text"]))),
    CONSTRAINT "service_request_status_check" CHECK (("status" = ANY (ARRAY['open'::"text", 'in-progress'::"text", 'approved'::"text", 'declined'::"text", 'resolved'::"text", 'withdrawn'::"text"]))),
    CONSTRAINT "service_request_type_check" CHECK (("type" = ANY (ARRAY['leave'::"text", 'certificate'::"text", 'fee'::"text", 'transport'::"text", 'records'::"text", 'complaint'::"text", 'other'::"text"])))
);


--
-- Name: service_request_counter; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."service_request_counter" (
    "workspace_id" "text" NOT NULL,
    "last" integer DEFAULT 0 NOT NULL
);


--
-- Name: service_request_update; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."service_request_update" (
    "id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "request_id" "text" NOT NULL,
    "kind" "text" NOT NULL,
    "body" "text" DEFAULT ''::"text" NOT NULL,
    "internal" boolean DEFAULT false NOT NULL,
    "author_name" "text" NOT NULL,
    "author_kind" "text" DEFAULT 'staff'::"text" NOT NULL,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL
);


--
-- Name: session; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."session" (
    "id" "text" NOT NULL,
    "expires_at" timestamp without time zone NOT NULL,
    "token" "text" NOT NULL,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "updated_at" timestamp without time zone NOT NULL,
    "ip_address" "text",
    "user_agent" "text",
    "user_id" "text" NOT NULL
);


--
-- Name: sso_provider; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."sso_provider" (
    "id" "text" NOT NULL,
    "issuer" "text" NOT NULL,
    "oidc_config" "text",
    "saml_config" "text",
    "user_id" "text",
    "provider_id" "text" NOT NULL,
    "organization_id" "text",
    "domain" "text" NOT NULL
);


--
-- Name: staff_day; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."staff_day" (
    "id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "staff_id" "text" NOT NULL,
    "date" "date" NOT NULL,
    "state" "text" NOT NULL,
    "note" "text" DEFAULT ''::"text" NOT NULL,
    "marked_by_id" "text",
    "marked_by_name" "text" DEFAULT ''::"text" NOT NULL,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "updated_at" timestamp without time zone DEFAULT "now"() NOT NULL
);


--
-- Name: staff_member; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."staff_member" (
    "id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "employee_id" "text",
    "first_name" "text" NOT NULL,
    "last_name" "text" DEFAULT ''::"text" NOT NULL,
    "category" "text" DEFAULT 'teaching'::"text" NOT NULL,
    "designation" "text" DEFAULT ''::"text" NOT NULL,
    "department" "text" DEFAULT ''::"text" NOT NULL,
    "gender" "text",
    "date_of_birth" "date",
    "joined_on" "date",
    "phone" "text" DEFAULT ''::"text" NOT NULL,
    "email" "text" DEFAULT ''::"text" NOT NULL,
    "address" "text" DEFAULT ''::"text" NOT NULL,
    "qualification" "text" DEFAULT ''::"text" NOT NULL,
    "status" "text" DEFAULT 'active'::"text" NOT NULL,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "updated_at" timestamp without time zone DEFAULT "now"() NOT NULL
);


--
-- Name: staff_shift; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."staff_shift" (
    "id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "staff_id" "text" NOT NULL,
    "weekday" integer NOT NULL,
    "start_time" "text" NOT NULL,
    "end_time" "text" NOT NULL,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "updated_at" timestamp without time zone DEFAULT "now"() NOT NULL
);


--
-- Name: student; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."student" (
    "id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "admission_number" "text",
    "first_name" "text" NOT NULL,
    "last_name" "text" DEFAULT ''::"text" NOT NULL,
    "gender" "text",
    "date_of_birth" "date",
    "admission_date" "date",
    "address" "text" DEFAULT ''::"text" NOT NULL,
    "class_id" "text",
    "section_id" "text",
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "updated_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "status" "text" DEFAULT 'active'::"text" NOT NULL
);


--
-- Name: student_year; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."student_year" (
    "id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "academic_year_id" "text" NOT NULL,
    "student_id" "text" NOT NULL,
    "class_id" "text",
    "class_name" "text" DEFAULT ''::"text" NOT NULL,
    "section_id" "text",
    "section_name" "text" DEFAULT ''::"text" NOT NULL,
    "outcome" "text" NOT NULL,
    "moved_to" "text" DEFAULT ''::"text" NOT NULL,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "updated_at" timestamp without time zone DEFAULT "now"() NOT NULL
);


--
-- Name: subject; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."subject" (
    "id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "name" "text" NOT NULL,
    "code" "text" DEFAULT ''::"text" NOT NULL,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "updated_at" timestamp without time zone DEFAULT "now"() NOT NULL
);


--
-- Name: syllabus; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."syllabus" (
    "id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "academic_year_id" "text" NOT NULL,
    "class_id" "text" NOT NULL,
    "subject_id" "text" NOT NULL,
    "published_version" integer,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "updated_at" timestamp without time zone DEFAULT "now"() NOT NULL
);


--
-- Name: syllabus_coverage; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."syllabus_coverage" (
    "id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "syllabus_id" "text" NOT NULL,
    "section_id" "text",
    "lineage" "text" NOT NULL,
    "covered_on" "date" NOT NULL,
    "note" "text" DEFAULT ''::"text" NOT NULL,
    "marked_by_id" "text",
    "marked_by_name" "text" NOT NULL,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL
);


--
-- Name: syllabus_topic; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."syllabus_topic" (
    "id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "version_id" "text" NOT NULL,
    "lineage" "text" NOT NULL,
    "unit" "text" NOT NULL,
    "position" integer NOT NULL,
    "title" "text" NOT NULL,
    "outcomes" "text" DEFAULT ''::"text" NOT NULL,
    "planned_by" "date",
    "lessons" integer DEFAULT 0 NOT NULL,
    CONSTRAINT "syllabus_topic_lessons_check" CHECK (("lessons" >= 0))
);


--
-- Name: syllabus_version; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."syllabus_version" (
    "id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "syllabus_id" "text" NOT NULL,
    "version" integer NOT NULL,
    "status" "text" DEFAULT 'draft'::"text" NOT NULL,
    "note" "text" DEFAULT ''::"text" NOT NULL,
    "created_by_name" "text" NOT NULL,
    "published_at" timestamp without time zone,
    "published_by_name" "text" DEFAULT ''::"text" NOT NULL,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "updated_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    CONSTRAINT "syllabus_version_status_check" CHECK (("status" = ANY (ARRAY['draft'::"text", 'published'::"text", 'superseded'::"text"])))
);


--
-- Name: timetable_cover; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."timetable_cover" (
    "id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "class_id" "text" NOT NULL,
    "section_id" "text",
    "period_id" "text" NOT NULL,
    "date" "date" NOT NULL,
    "day" "text" NOT NULL,
    "substitute_id" "text" NOT NULL,
    "absent_teacher_id" "text",
    "reason" "text" DEFAULT ''::"text" NOT NULL,
    "actor_id" "text",
    "actor_name" "text" DEFAULT ''::"text" NOT NULL,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "updated_at" timestamp without time zone DEFAULT "now"() NOT NULL
);


--
-- Name: timetable_entry; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."timetable_entry" (
    "id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "class_id" "text" NOT NULL,
    "section_id" "text",
    "day" "text" NOT NULL,
    "period_id" "text" NOT NULL,
    "subject_id" "text" NOT NULL,
    "teacher_id" "text",
    "room" "text" DEFAULT ''::"text" NOT NULL,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "updated_at" timestamp without time zone DEFAULT "now"() NOT NULL
);


--
-- Name: transport_allocation; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."transport_allocation" (
    "id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "route_id" "text" NOT NULL,
    "student_id" "text" NOT NULL,
    "stop_id" "text",
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "updated_at" timestamp without time zone DEFAULT "now"() NOT NULL
);


--
-- Name: transport_boarding; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."transport_boarding" (
    "id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "route_id" "text" NOT NULL,
    "student_id" "text" NOT NULL,
    "day" "date" NOT NULL,
    "direction" "text" NOT NULL,
    "status" "text" NOT NULL,
    "boarded_at" timestamp without time zone,
    "alighted_at" timestamp without time zone,
    "recorded_by" "text" DEFAULT ''::"text" NOT NULL,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "updated_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    CONSTRAINT "transport_boarding_direction_check" CHECK (("direction" = ANY (ARRAY['pickup'::"text", 'drop'::"text"]))),
    CONSTRAINT "transport_boarding_status_check" CHECK (("status" = ANY (ARRAY['boarded'::"text", 'alighted'::"text", 'absent'::"text"])))
);


--
-- Name: transport_route; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."transport_route" (
    "id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "name" "text" NOT NULL,
    "code" "text" NOT NULL,
    "vehicle_id" "text",
    "monthly_fee" bigint DEFAULT 0 NOT NULL,
    "active" boolean DEFAULT true NOT NULL,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "updated_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    CONSTRAINT "transport_route_fee_check" CHECK (("monthly_fee" >= 0))
);


--
-- Name: transport_stop; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."transport_stop" (
    "id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "route_id" "text" NOT NULL,
    "name" "text" NOT NULL,
    "position" integer DEFAULT 0 NOT NULL,
    "pickup_time" time without time zone,
    "drop_time" time without time zone,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "updated_at" timestamp without time zone DEFAULT "now"() NOT NULL
);


--
-- Name: transport_vehicle; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."transport_vehicle" (
    "id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "name" "text" NOT NULL,
    "registration_number" "text" NOT NULL,
    "capacity" integer DEFAULT 30 NOT NULL,
    "driver_name" "text" DEFAULT ''::"text" NOT NULL,
    "driver_phone" "text" DEFAULT ''::"text" NOT NULL,
    "active" boolean DEFAULT true NOT NULL,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "updated_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "attendant_name" "text" DEFAULT ''::"text" NOT NULL,
    "accessible" boolean DEFAULT false NOT NULL,
    CONSTRAINT "transport_vehicle_capacity_check" CHECK (("capacity" > 0))
);


--
-- Name: two_factor; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."two_factor" (
    "id" "text" NOT NULL,
    "secret" "text" NOT NULL,
    "backup_codes" "text" NOT NULL,
    "user_id" "text" NOT NULL,
    "verified" boolean DEFAULT true,
    "failed_verification_count" integer DEFAULT 0,
    "locked_until" timestamp without time zone
);


--
-- Name: user; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."user" (
    "id" "text" NOT NULL,
    "name" "text" NOT NULL,
    "email" "text" NOT NULL,
    "email_verified" boolean DEFAULT false NOT NULL,
    "image" "text",
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "updated_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "two_factor_enabled" boolean DEFAULT false,
    "theme" "text" DEFAULT 'system'::"text" NOT NULL
);


--
-- Name: verification; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."verification" (
    "id" "text" NOT NULL,
    "identifier" "text" NOT NULL,
    "value" "text" NOT NULL,
    "expires_at" timestamp without time zone NOT NULL,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "updated_at" timestamp without time zone DEFAULT "now"() NOT NULL
);


--
-- Name: workflow_case; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."workflow_case" (
    "id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "flow_id" "text",
    "route" "jsonb" NOT NULL,
    "title" "text" NOT NULL,
    "details" "text" DEFAULT ''::"text" NOT NULL,
    "amount" bigint,
    "state" "text" DEFAULT 'pending'::"text" NOT NULL,
    "requested_by_id" "text",
    "requested_by_name" "text" DEFAULT ''::"text" NOT NULL,
    "step" integer DEFAULT 0 NOT NULL,
    "step_started_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "escalations" integer DEFAULT 0 NOT NULL,
    "round" integer DEFAULT 0 NOT NULL,
    "stalled" boolean DEFAULT false NOT NULL,
    "handed_to" "jsonb" DEFAULT '{}'::"jsonb" NOT NULL,
    "decided_at" timestamp without time zone,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "updated_at" timestamp without time zone DEFAULT "now"() NOT NULL
);


--
-- Name: workflow_event; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."workflow_event" (
    "id" "text" NOT NULL,
    "case_id" "text" NOT NULL,
    "kind" "text" NOT NULL,
    "step" integer,
    "round" integer DEFAULT 0 NOT NULL,
    "escalation_no" integer,
    "actor_id" "text",
    "actor_name" "text" DEFAULT ''::"text" NOT NULL,
    "note" "text" DEFAULT ''::"text" NOT NULL,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL
);


--
-- Name: workflow_flow; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."workflow_flow" (
    "id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "name" "text" NOT NULL,
    "description" "text" DEFAULT ''::"text" NOT NULL,
    "ask_amount" boolean DEFAULT false NOT NULL,
    "escalate_after_hours" integer,
    "escalate_role" "text",
    "escalate_member_id" "text",
    "steps" "jsonb" DEFAULT '[]'::"jsonb" NOT NULL,
    "active" boolean DEFAULT false NOT NULL,
    "created_by_id" "text",
    "created_by_name" "text" DEFAULT ''::"text" NOT NULL,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "updated_at" timestamp without time zone DEFAULT "now"() NOT NULL
);


--
-- Name: workspace; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."workspace" (
    "id" "text" NOT NULL,
    "user_id" "text" NOT NULL,
    "name" "text" NOT NULL,
    "code" "text" DEFAULT ''::"text" NOT NULL,
    "type" "text" DEFAULT ''::"text" NOT NULL,
    "other_type" "text" DEFAULT ''::"text" NOT NULL,
    "affiliation_board" "text" DEFAULT ''::"text" NOT NULL,
    "affiliation_number" "text" DEFAULT ''::"text" NOT NULL,
    "registration_number" "text" DEFAULT ''::"text" NOT NULL,
    "establishment_year" "text" DEFAULT ''::"text" NOT NULL,
    "country_code" "text" DEFAULT ''::"text" NOT NULL,
    "country" "text" DEFAULT ''::"text" NOT NULL,
    "state_code" "text" DEFAULT ''::"text" NOT NULL,
    "state" "text" DEFAULT ''::"text" NOT NULL,
    "city_id" "text" DEFAULT ''::"text" NOT NULL,
    "city" "text" DEFAULT ''::"text" NOT NULL,
    "pin_code" "text" DEFAULT ''::"text" NOT NULL,
    "address" "text" DEFAULT ''::"text" NOT NULL,
    "principal_name" "text" DEFAULT ''::"text" NOT NULL,
    "correspondent_name" "text" DEFAULT ''::"text" NOT NULL,
    "admin_contact" "text" DEFAULT ''::"text" NOT NULL,
    "finance_contact" "text" DEFAULT ''::"text" NOT NULL,
    "phone" "text" DEFAULT ''::"text" NOT NULL,
    "contact_email" "text" DEFAULT ''::"text" NOT NULL,
    "website" "text" DEFAULT ''::"text" NOT NULL,
    "language" "text" DEFAULT 'en'::"text" NOT NULL,
    "timezone" "text" DEFAULT 'UTC'::"text" NOT NULL,
    "date_format" "text" DEFAULT 'DD/MM/YYYY'::"text" NOT NULL,
    "currency" "text" DEFAULT 'USD'::"text" NOT NULL,
    "working_week" "jsonb" DEFAULT '[]'::"jsonb" NOT NULL,
    "saturday_working" boolean DEFAULT false NOT NULL,
    "start_time" "text" DEFAULT '08:00'::"text" NOT NULL,
    "end_time" "text" DEFAULT '16:00'::"text" NOT NULL,
    "branding" "jsonb" DEFAULT '{"loginLogo": null, "primaryColor": "", "reportCardLogo": null, "institutionLogo": null, "certificateHeader": null}'::"jsonb" NOT NULL,
    "plan_id" "text" DEFAULT 'free'::"text" NOT NULL,
    "billing_cycle" "text" DEFAULT 'monthly'::"text" NOT NULL,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "updated_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "subdomain" "text" DEFAULT ''::"text" NOT NULL,
    "postal_exists" boolean,
    "promo_code" "text" DEFAULT ''::"text" NOT NULL,
    "saturday_off" "text" DEFAULT 'none'::"text" NOT NULL,
    "setup_source" "text",
    "institution_kind" "text" DEFAULT ''::"text" NOT NULL,
    "registration" "jsonb" DEFAULT '{"levels": [], "termSystem": "", "creditSystem": "", "governmentId": ""}'::"jsonb" NOT NULL,
    "absence_alerts" boolean DEFAULT false NOT NULL
);


--
-- Name: workspace_invitation; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."workspace_invitation" (
    "id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "email" "text" NOT NULL,
    "role" "text" NOT NULL,
    "token_hash" "text" NOT NULL,
    "invited_by" "text",
    "expires_at" timestamp without time zone NOT NULL,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "last_sent_at" timestamp without time zone DEFAULT "now"() NOT NULL
);


--
-- Name: workspace_member; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE "public"."workspace_member" (
    "id" "text" NOT NULL,
    "workspace_id" "text" NOT NULL,
    "user_id" "text" NOT NULL,
    "role" "text" DEFAULT 'staff'::"text" NOT NULL,
    "created_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "updated_at" timestamp without time zone DEFAULT "now"() NOT NULL,
    "last_active_at" timestamp without time zone DEFAULT "now"() NOT NULL
);


--
-- Name: academic_calendar_event academic_calendar_event_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."academic_calendar_event"
    ADD CONSTRAINT "academic_calendar_event_pkey" PRIMARY KEY ("id");


--
-- Name: academic_period academic_period_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."academic_period"
    ADD CONSTRAINT "academic_period_pkey" PRIMARY KEY ("id");


--
-- Name: academic_year_event academic_year_event_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."academic_year_event"
    ADD CONSTRAINT "academic_year_event_pkey" PRIMARY KEY ("id");


--
-- Name: academic_year academic_year_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."academic_year"
    ADD CONSTRAINT "academic_year_pkey" PRIMARY KEY ("id");


--
-- Name: account account_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."account"
    ADD CONSTRAINT "account_pkey" PRIMARY KEY ("id");


--
-- Name: ai_message ai_message_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."ai_message"
    ADD CONSTRAINT "ai_message_pkey" PRIMARY KEY ("id");


--
-- Name: ai_thread ai_thread_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."ai_thread"
    ADD CONSTRAINT "ai_thread_pkey" PRIMARY KEY ("id");


--
-- Name: applicant_document applicant_document_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."applicant_document"
    ADD CONSTRAINT "applicant_document_pkey" PRIMARY KEY ("id");


--
-- Name: applicant applicant_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."applicant"
    ADD CONSTRAINT "applicant_pkey" PRIMARY KEY ("id");


--
-- Name: attendance_correction attendance_correction_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."attendance_correction"
    ADD CONSTRAINT "attendance_correction_pkey" PRIMARY KEY ("id");


--
-- Name: attendance_period_record attendance_period_record_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."attendance_period_record"
    ADD CONSTRAINT "attendance_period_record_pkey" PRIMARY KEY ("id");


--
-- Name: attendance_period_register attendance_period_register_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."attendance_period_register"
    ADD CONSTRAINT "attendance_period_register_pkey" PRIMARY KEY ("id");


--
-- Name: attendance_record attendance_record_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."attendance_record"
    ADD CONSTRAINT "attendance_record_pkey" PRIMARY KEY ("id");


--
-- Name: attendance_register attendance_register_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."attendance_register"
    ADD CONSTRAINT "attendance_register_pkey" PRIMARY KEY ("id");


--
-- Name: canteen_cover canteen_cover_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."canteen_cover"
    ADD CONSTRAINT "canteen_cover_pkey" PRIMARY KEY ("id");


--
-- Name: canteen_diet canteen_diet_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."canteen_diet"
    ADD CONSTRAINT "canteen_diet_pkey" PRIMARY KEY ("id");


--
-- Name: canteen_enrolment canteen_enrolment_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."canteen_enrolment"
    ADD CONSTRAINT "canteen_enrolment_pkey" PRIMARY KEY ("id");


--
-- Name: canteen_event canteen_event_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."canteen_event"
    ADD CONSTRAINT "canteen_event_pkey" PRIMARY KEY ("id");


--
-- Name: canteen_item canteen_item_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."canteen_item"
    ADD CONSTRAINT "canteen_item_pkey" PRIMARY KEY ("id");


--
-- Name: canteen_ledger canteen_ledger_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."canteen_ledger"
    ADD CONSTRAINT "canteen_ledger_pkey" PRIMARY KEY ("id");


--
-- Name: canteen_order_counter canteen_order_counter_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."canteen_order_counter"
    ADD CONSTRAINT "canteen_order_counter_pkey" PRIMARY KEY ("workspace_id");


--
-- Name: canteen_order_line canteen_order_line_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."canteen_order_line"
    ADD CONSTRAINT "canteen_order_line_pkey" PRIMARY KEY ("id");


--
-- Name: canteen_order canteen_order_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."canteen_order"
    ADD CONSTRAINT "canteen_order_pkey" PRIMARY KEY ("id");


--
-- Name: canteen_plan canteen_plan_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."canteen_plan"
    ADD CONSTRAINT "canteen_plan_pkey" PRIMARY KEY ("id");


--
-- Name: canteen_wallet canteen_wallet_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."canteen_wallet"
    ADD CONSTRAINT "canteen_wallet_pkey" PRIMARY KEY ("id");


--
-- Name: card_access card_access_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."card_access"
    ADD CONSTRAINT "card_access_pkey" PRIMARY KEY ("id");


--
-- Name: card_counter card_counter_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."card_counter"
    ADD CONSTRAINT "card_counter_pkey" PRIMARY KEY ("workspace_id");


--
-- Name: card_credential card_credential_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."card_credential"
    ADD CONSTRAINT "card_credential_pkey" PRIMARY KEY ("id");


--
-- Name: card_event card_event_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."card_event"
    ADD CONSTRAINT "card_event_pkey" PRIMARY KEY ("id");


--
-- Name: card_scan card_scan_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."card_scan"
    ADD CONSTRAINT "card_scan_pkey" PRIMARY KEY ("id");


--
-- Name: card_template card_template_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."card_template"
    ADD CONSTRAINT "card_template_pkey" PRIMARY KEY ("id");


--
-- Name: card_zone card_zone_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."card_zone"
    ADD CONSTRAINT "card_zone_pkey" PRIMARY KEY ("id");


--
-- Name: certificate_counter certificate_counter_workspace_id_prefix_year_pk; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."certificate_counter"
    ADD CONSTRAINT "certificate_counter_workspace_id_prefix_year_pk" PRIMARY KEY ("workspace_id", "prefix", "year");


--
-- Name: certificate certificate_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."certificate"
    ADD CONSTRAINT "certificate_pkey" PRIMARY KEY ("id");


--
-- Name: certificate_template certificate_template_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."certificate_template"
    ADD CONSTRAINT "certificate_template_pkey" PRIMARY KEY ("id");


--
-- Name: certificate_template_version certificate_template_version_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."certificate_template_version"
    ADD CONSTRAINT "certificate_template_version_pkey" PRIMARY KEY ("id");


--
-- Name: class_section class_section_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."class_section"
    ADD CONSTRAINT "class_section_pkey" PRIMARY KEY ("id");


--
-- Name: conversation_message conversation_message_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."conversation_message"
    ADD CONSTRAINT "conversation_message_pkey" PRIMARY KEY ("id");


--
-- Name: conversation conversation_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."conversation"
    ADD CONSTRAINT "conversation_pkey" PRIMARY KEY ("id");


--
-- Name: conversation_reader conversation_reader_conversation_id_user_id_pk; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."conversation_reader"
    ADD CONSTRAINT "conversation_reader_conversation_id_user_id_pk" PRIMARY KEY ("conversation_id", "user_id");


--
-- Name: conversation_staff conversation_staff_conversation_id_member_id_pk; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."conversation_staff"
    ADD CONSTRAINT "conversation_staff_conversation_id_member_id_pk" PRIMARY KEY ("conversation_id", "member_id");


--
-- Name: data_export data_export_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."data_export"
    ADD CONSTRAINT "data_export_pkey" PRIMARY KEY ("id");


--
-- Name: data_import data_import_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."data_import"
    ADD CONSTRAINT "data_import_pkey" PRIMARY KEY ("id");


--
-- Name: data_restore_check data_restore_check_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."data_restore_check"
    ADD CONSTRAINT "data_restore_check_pkey" PRIMARY KEY ("id");


--
-- Name: exam_paper exam_paper_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."exam_paper"
    ADD CONSTRAINT "exam_paper_pkey" PRIMARY KEY ("id");


--
-- Name: exam exam_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."exam"
    ADD CONSTRAINT "exam_pkey" PRIMARY KEY ("id");


--
-- Name: fee_charge fee_charge_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."fee_charge"
    ADD CONSTRAINT "fee_charge_pkey" PRIMARY KEY ("id");


--
-- Name: fee_item fee_item_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."fee_item"
    ADD CONSTRAINT "fee_item_pkey" PRIMARY KEY ("id");


--
-- Name: fee_payment_line fee_payment_line_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."fee_payment_line"
    ADD CONSTRAINT "fee_payment_line_pkey" PRIMARY KEY ("id");


--
-- Name: fee_payment fee_payment_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."fee_payment"
    ADD CONSTRAINT "fee_payment_pkey" PRIMARY KEY ("id");


--
-- Name: fee_receipt_counter fee_receipt_counter_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."fee_receipt_counter"
    ADD CONSTRAINT "fee_receipt_counter_pkey" PRIMARY KEY ("workspace_id");


--
-- Name: fee_refund fee_refund_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."fee_refund"
    ADD CONSTRAINT "fee_refund_pkey" PRIMARY KEY ("id");


--
-- Name: form_class form_class_form_id_class_id_pk; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."form_class"
    ADD CONSTRAINT "form_class_form_id_class_id_pk" PRIMARY KEY ("form_id", "class_id");


--
-- Name: form form_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."form"
    ADD CONSTRAINT "form_pkey" PRIMARY KEY ("id");


--
-- Name: form_recipient form_recipient_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."form_recipient"
    ADD CONSTRAINT "form_recipient_pkey" PRIMARY KEY ("id");


--
-- Name: form_response form_response_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."form_response"
    ADD CONSTRAINT "form_response_pkey" PRIMARY KEY ("id");


--
-- Name: form_reviewer form_reviewer_form_id_member_id_pk; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."form_reviewer"
    ADD CONSTRAINT "form_reviewer_form_id_member_id_pk" PRIMARY KEY ("form_id", "member_id");


--
-- Name: form_version form_version_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."form_version"
    ADD CONSTRAINT "form_version_pkey" PRIMARY KEY ("id");


--
-- Name: gate_appointment gate_appointment_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."gate_appointment"
    ADD CONSTRAINT "gate_appointment_pkey" PRIMARY KEY ("id");


--
-- Name: gate_event gate_event_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."gate_event"
    ADD CONSTRAINT "gate_event_pkey" PRIMARY KEY ("id");


--
-- Name: gate_pickup_permission gate_pickup_permission_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."gate_pickup_permission"
    ADD CONSTRAINT "gate_pickup_permission_pkey" PRIMARY KEY ("id");


--
-- Name: gate_release gate_release_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."gate_release"
    ADD CONSTRAINT "gate_release_pkey" PRIMARY KEY ("id");


--
-- Name: gate_visit gate_visit_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."gate_visit"
    ADD CONSTRAINT "gate_visit_pkey" PRIMARY KEY ("id");


--
-- Name: guardian guardian_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."guardian"
    ADD CONSTRAINT "guardian_pkey" PRIMARY KEY ("id");


--
-- Name: homework_assignment homework_assignment_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."homework_assignment"
    ADD CONSTRAINT "homework_assignment_pkey" PRIMARY KEY ("id");


--
-- Name: homework_submission homework_submission_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."homework_submission"
    ADD CONSTRAINT "homework_submission_pkey" PRIMARY KEY ("id");


--
-- Name: hostel_allocation hostel_allocation_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."hostel_allocation"
    ADD CONSTRAINT "hostel_allocation_pkey" PRIMARY KEY ("id");


--
-- Name: hostel_bed hostel_bed_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."hostel_bed"
    ADD CONSTRAINT "hostel_bed_pkey" PRIMARY KEY ("id");


--
-- Name: hostel_building hostel_building_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."hostel_building"
    ADD CONSTRAINT "hostel_building_pkey" PRIMARY KEY ("id");


--
-- Name: hostel_leave hostel_leave_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."hostel_leave"
    ADD CONSTRAINT "hostel_leave_pkey" PRIMARY KEY ("id");


--
-- Name: hostel_roll_call hostel_roll_call_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."hostel_roll_call"
    ADD CONSTRAINT "hostel_roll_call_pkey" PRIMARY KEY ("id");


--
-- Name: hostel_room hostel_room_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."hostel_room"
    ADD CONSTRAINT "hostel_room_pkey" PRIMARY KEY ("id");


--
-- Name: integration_audit integration_audit_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."integration_audit"
    ADD CONSTRAINT "integration_audit_pkey" PRIMARY KEY ("id");


--
-- Name: integration_client integration_client_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."integration_client"
    ADD CONSTRAINT "integration_client_pkey" PRIMARY KEY ("id");


--
-- Name: integration_delivery integration_delivery_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."integration_delivery"
    ADD CONSTRAINT "integration_delivery_pkey" PRIMARY KEY ("id");


--
-- Name: integration_webhook integration_webhook_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."integration_webhook"
    ADD CONSTRAINT "integration_webhook_pkey" PRIMARY KEY ("id");


--
-- Name: leave_entitlement leave_entitlement_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."leave_entitlement"
    ADD CONSTRAINT "leave_entitlement_pkey" PRIMARY KEY ("id");


--
-- Name: leave_request leave_request_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."leave_request"
    ADD CONSTRAINT "leave_request_pkey" PRIMARY KEY ("id");


--
-- Name: leave_type leave_type_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."leave_type"
    ADD CONSTRAINT "leave_type_pkey" PRIMARY KEY ("id");


--
-- Name: library_book library_book_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."library_book"
    ADD CONSTRAINT "library_book_pkey" PRIMARY KEY ("id");


--
-- Name: library_loan library_loan_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."library_loan"
    ADD CONSTRAINT "library_loan_pkey" PRIMARY KEY ("id");


--
-- Name: library_rule library_rule_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."library_rule"
    ADD CONSTRAINT "library_rule_pkey" PRIMARY KEY ("workspace_id");


--
-- Name: message_delivery message_delivery_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."message_delivery"
    ADD CONSTRAINT "message_delivery_pkey" PRIMARY KEY ("id");


--
-- Name: notice_class notice_class_notice_id_class_id_pk; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."notice_class"
    ADD CONSTRAINT "notice_class_notice_id_class_id_pk" PRIMARY KEY ("notice_id", "class_id");


--
-- Name: notice notice_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."notice"
    ADD CONSTRAINT "notice_pkey" PRIMARY KEY ("id");


--
-- Name: notice_receipt notice_receipt_notice_id_user_id_pk; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."notice_receipt"
    ADD CONSTRAINT "notice_receipt_notice_id_user_id_pk" PRIMARY KEY ("notice_id", "user_id");


--
-- Name: paper_blueprint paper_blueprint_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."paper_blueprint"
    ADD CONSTRAINT "paper_blueprint_pkey" PRIMARY KEY ("id");


--
-- Name: paper_draw paper_draw_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."paper_draw"
    ADD CONSTRAINT "paper_draw_pkey" PRIMARY KEY ("id");


--
-- Name: passkey passkey_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."passkey"
    ADD CONSTRAINT "passkey_pkey" PRIMARY KEY ("id");


--
-- Name: pay_run pay_run_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."pay_run"
    ADD CONSTRAINT "pay_run_pkey" PRIMARY KEY ("id");


--
-- Name: payslip_line payslip_line_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."payslip_line"
    ADD CONSTRAINT "payslip_line_pkey" PRIMARY KEY ("id");


--
-- Name: payslip payslip_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."payslip"
    ADD CONSTRAINT "payslip_pkey" PRIMARY KEY ("id");


--
-- Name: period period_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."period"
    ADD CONSTRAINT "period_pkey" PRIMARY KEY ("id");


--
-- Name: question_event question_event_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."question_event"
    ADD CONSTRAINT "question_event_pkey" PRIMARY KEY ("id");


--
-- Name: question question_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."question"
    ADD CONSTRAINT "question_pkey" PRIMARY KEY ("id");


--
-- Name: question_version question_version_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."question_version"
    ADD CONSTRAINT "question_version_pkey" PRIMARY KEY ("id");


--
-- Name: rate_limit rate_limit_key_unique; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."rate_limit"
    ADD CONSTRAINT "rate_limit_key_unique" UNIQUE ("key");


--
-- Name: rate_limit rate_limit_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."rate_limit"
    ADD CONSTRAINT "rate_limit_pkey" PRIMARY KEY ("id");


--
-- Name: record_activity record_activity_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."record_activity"
    ADD CONSTRAINT "record_activity_pkey" PRIMARY KEY ("id");


--
-- Name: record_file record_file_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."record_file"
    ADD CONSTRAINT "record_file_pkey" PRIMARY KEY ("id");


--
-- Name: record_meeting record_meeting_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."record_meeting"
    ADD CONSTRAINT "record_meeting_pkey" PRIMARY KEY ("id");


--
-- Name: record_note record_note_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."record_note"
    ADD CONSTRAINT "record_note_pkey" PRIMARY KEY ("id");


--
-- Name: record_task record_task_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."record_task"
    ADD CONSTRAINT "record_task_pkey" PRIMARY KEY ("id");


--
-- Name: reimbursement reimbursement_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."reimbursement"
    ADD CONSTRAINT "reimbursement_pkey" PRIMARY KEY ("id");


--
-- Name: report_release report_release_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."report_release"
    ADD CONSTRAINT "report_release_pkey" PRIMARY KEY ("id");


--
-- Name: report_remark report_remark_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."report_remark"
    ADD CONSTRAINT "report_remark_pkey" PRIMARY KEY ("id");


--
-- Name: salary_component salary_component_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."salary_component"
    ADD CONSTRAINT "salary_component_pkey" PRIMARY KEY ("id");


--
-- Name: salary_structure salary_structure_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."salary_structure"
    ADD CONSTRAINT "salary_structure_pkey" PRIMARY KEY ("id");


--
-- Name: scholarship_adjustment scholarship_adjustment_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."scholarship_adjustment"
    ADD CONSTRAINT "scholarship_adjustment_pkey" PRIMARY KEY ("id");


--
-- Name: scholarship_award scholarship_award_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."scholarship_award"
    ADD CONSTRAINT "scholarship_award_pkey" PRIMARY KEY ("id");


--
-- Name: scholarship_scheme scholarship_scheme_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."scholarship_scheme"
    ADD CONSTRAINT "scholarship_scheme_pkey" PRIMARY KEY ("id");


--
-- Name: school_class school_class_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."school_class"
    ADD CONSTRAINT "school_class_pkey" PRIMARY KEY ("id");


--
-- Name: security_event security_event_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."security_event"
    ADD CONSTRAINT "security_event_pkey" PRIMARY KEY ("id");


--
-- Name: service_request_counter service_request_counter_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."service_request_counter"
    ADD CONSTRAINT "service_request_counter_pkey" PRIMARY KEY ("workspace_id");


--
-- Name: service_request service_request_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."service_request"
    ADD CONSTRAINT "service_request_pkey" PRIMARY KEY ("id");


--
-- Name: service_request_update service_request_update_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."service_request_update"
    ADD CONSTRAINT "service_request_update_pkey" PRIMARY KEY ("id");


--
-- Name: session session_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."session"
    ADD CONSTRAINT "session_pkey" PRIMARY KEY ("id");


--
-- Name: session session_token_unique; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."session"
    ADD CONSTRAINT "session_token_unique" UNIQUE ("token");


--
-- Name: sso_provider sso_provider_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."sso_provider"
    ADD CONSTRAINT "sso_provider_pkey" PRIMARY KEY ("id");


--
-- Name: sso_provider sso_provider_provider_id_unique; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."sso_provider"
    ADD CONSTRAINT "sso_provider_provider_id_unique" UNIQUE ("provider_id");


--
-- Name: staff_day staff_day_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."staff_day"
    ADD CONSTRAINT "staff_day_pkey" PRIMARY KEY ("id");


--
-- Name: staff_member staff_member_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."staff_member"
    ADD CONSTRAINT "staff_member_pkey" PRIMARY KEY ("id");


--
-- Name: staff_shift staff_shift_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."staff_shift"
    ADD CONSTRAINT "staff_shift_pkey" PRIMARY KEY ("id");


--
-- Name: student student_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."student"
    ADD CONSTRAINT "student_pkey" PRIMARY KEY ("id");


--
-- Name: student_year student_year_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."student_year"
    ADD CONSTRAINT "student_year_pkey" PRIMARY KEY ("id");


--
-- Name: subject subject_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."subject"
    ADD CONSTRAINT "subject_pkey" PRIMARY KEY ("id");


--
-- Name: syllabus_coverage syllabus_coverage_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."syllabus_coverage"
    ADD CONSTRAINT "syllabus_coverage_pkey" PRIMARY KEY ("id");


--
-- Name: syllabus syllabus_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."syllabus"
    ADD CONSTRAINT "syllabus_pkey" PRIMARY KEY ("id");


--
-- Name: syllabus_topic syllabus_topic_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."syllabus_topic"
    ADD CONSTRAINT "syllabus_topic_pkey" PRIMARY KEY ("id");


--
-- Name: syllabus_version syllabus_version_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."syllabus_version"
    ADD CONSTRAINT "syllabus_version_pkey" PRIMARY KEY ("id");


--
-- Name: timetable_cover timetable_cover_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."timetable_cover"
    ADD CONSTRAINT "timetable_cover_pkey" PRIMARY KEY ("id");


--
-- Name: timetable_entry timetable_entry_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."timetable_entry"
    ADD CONSTRAINT "timetable_entry_pkey" PRIMARY KEY ("id");


--
-- Name: transport_allocation transport_allocation_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."transport_allocation"
    ADD CONSTRAINT "transport_allocation_pkey" PRIMARY KEY ("id");


--
-- Name: transport_boarding transport_boarding_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."transport_boarding"
    ADD CONSTRAINT "transport_boarding_pkey" PRIMARY KEY ("id");


--
-- Name: transport_route transport_route_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."transport_route"
    ADD CONSTRAINT "transport_route_pkey" PRIMARY KEY ("id");


--
-- Name: transport_stop transport_stop_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."transport_stop"
    ADD CONSTRAINT "transport_stop_pkey" PRIMARY KEY ("id");


--
-- Name: transport_vehicle transport_vehicle_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."transport_vehicle"
    ADD CONSTRAINT "transport_vehicle_pkey" PRIMARY KEY ("id");


--
-- Name: two_factor two_factor_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."two_factor"
    ADD CONSTRAINT "two_factor_pkey" PRIMARY KEY ("id");


--
-- Name: user user_email_unique; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."user"
    ADD CONSTRAINT "user_email_unique" UNIQUE ("email");


--
-- Name: user user_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."user"
    ADD CONSTRAINT "user_pkey" PRIMARY KEY ("id");


--
-- Name: verification verification_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."verification"
    ADD CONSTRAINT "verification_pkey" PRIMARY KEY ("id");


--
-- Name: workflow_case workflow_case_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."workflow_case"
    ADD CONSTRAINT "workflow_case_pkey" PRIMARY KEY ("id");


--
-- Name: workflow_event workflow_event_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."workflow_event"
    ADD CONSTRAINT "workflow_event_pkey" PRIMARY KEY ("id");


--
-- Name: workflow_flow workflow_flow_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."workflow_flow"
    ADD CONSTRAINT "workflow_flow_pkey" PRIMARY KEY ("id");


--
-- Name: workspace_invitation workspace_invitation_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."workspace_invitation"
    ADD CONSTRAINT "workspace_invitation_pkey" PRIMARY KEY ("id");


--
-- Name: workspace_invitation workspace_invitation_token_hash_unique; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."workspace_invitation"
    ADD CONSTRAINT "workspace_invitation_token_hash_unique" UNIQUE ("token_hash");


--
-- Name: workspace_member workspace_member_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."workspace_member"
    ADD CONSTRAINT "workspace_member_pkey" PRIMARY KEY ("id");


--
-- Name: workspace workspace_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."workspace"
    ADD CONSTRAINT "workspace_pkey" PRIMARY KEY ("id");


--
-- Name: academic_calendar_event_year_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "academic_calendar_event_year_idx" ON "public"."academic_calendar_event" USING "btree" ("academic_year_id");


--
-- Name: academic_calendar_event_year_start_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "academic_calendar_event_year_start_idx" ON "public"."academic_calendar_event" USING "btree" ("academic_year_id", "start_date");


--
-- Name: academic_period_single_active_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "academic_period_single_active_idx" ON "public"."academic_period" USING "btree" ("academic_year_id") WHERE ("status" = 'active'::"text");


--
-- Name: academic_period_year_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "academic_period_year_idx" ON "public"."academic_period" USING "btree" ("academic_year_id");


--
-- Name: academic_period_year_sequence_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "academic_period_year_sequence_idx" ON "public"."academic_period" USING "btree" ("academic_year_id", "sequence");


--
-- Name: academic_year_event_year_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "academic_year_event_year_idx" ON "public"."academic_year_event" USING "btree" ("academic_year_id");


--
-- Name: academic_year_single_current_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "academic_year_single_current_idx" ON "public"."academic_year" USING "btree" ("workspace_id") WHERE ("status" = 'current'::"text");


--
-- Name: academic_year_workspace_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "academic_year_workspace_idx" ON "public"."academic_year" USING "btree" ("workspace_id");


--
-- Name: account_userId_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "account_userId_idx" ON "public"."account" USING "btree" ("user_id");


--
-- Name: ai_message_thread_created_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "ai_message_thread_created_idx" ON "public"."ai_message" USING "btree" ("thread_id", "created_at");


--
-- Name: ai_thread_user_updated_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "ai_thread_user_updated_idx" ON "public"."ai_thread" USING "btree" ("user_id", "updated_at");


--
-- Name: applicant_class_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "applicant_class_idx" ON "public"."applicant" USING "btree" ("class_id");


--
-- Name: applicant_document_applicant_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "applicant_document_applicant_idx" ON "public"."applicant_document" USING "btree" ("applicant_id");


--
-- Name: applicant_document_name_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "applicant_document_name_idx" ON "public"."applicant_document" USING "btree" ("applicant_id", "lower"("name"));


--
-- Name: applicant_offer_section_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "applicant_offer_section_idx" ON "public"."applicant" USING "btree" ("offer_section_id");


--
-- Name: applicant_owner_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "applicant_owner_idx" ON "public"."applicant" USING "btree" ("workspace_id", "owner_id");


--
-- Name: applicant_workspace_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "applicant_workspace_idx" ON "public"."applicant" USING "btree" ("workspace_id", "stage");


--
-- Name: attendance_correction_place_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "attendance_correction_place_idx" ON "public"."attendance_correction" USING "btree" ("class_id", COALESCE("section_id", ''::"text"), "date");


--
-- Name: attendance_correction_student_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "attendance_correction_student_idx" ON "public"."attendance_correction" USING "btree" ("student_id", "date");


--
-- Name: attendance_correction_workspace_date_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "attendance_correction_workspace_date_idx" ON "public"."attendance_correction" USING "btree" ("workspace_id", "date");


--
-- Name: attendance_period_record_entry_date_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "attendance_period_record_entry_date_idx" ON "public"."attendance_period_record" USING "btree" ("entry_id", "date");


--
-- Name: attendance_period_record_student_entry_date_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "attendance_period_record_student_entry_date_idx" ON "public"."attendance_period_record" USING "btree" ("student_id", "entry_id", "date");


--
-- Name: attendance_period_record_workspace_date_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "attendance_period_record_workspace_date_idx" ON "public"."attendance_period_record" USING "btree" ("workspace_id", "date");


--
-- Name: attendance_period_register_entry_date_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "attendance_period_register_entry_date_idx" ON "public"."attendance_period_register" USING "btree" ("entry_id", "date");


--
-- Name: attendance_period_register_workspace_date_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "attendance_period_register_workspace_date_idx" ON "public"."attendance_period_register" USING "btree" ("workspace_id", "date");


--
-- Name: attendance_record_student_date_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "attendance_record_student_date_idx" ON "public"."attendance_record" USING "btree" ("student_id", "date");


--
-- Name: attendance_record_workspace_date_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "attendance_record_workspace_date_idx" ON "public"."attendance_record" USING "btree" ("workspace_id", "date");


--
-- Name: attendance_register_class_date_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "attendance_register_class_date_idx" ON "public"."attendance_register" USING "btree" ("workspace_id", "class_id", "date") WHERE ("section_id" IS NULL);


--
-- Name: attendance_register_section_date_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "attendance_register_section_date_idx" ON "public"."attendance_register" USING "btree" ("workspace_id", "class_id", "section_id", "date") WHERE ("section_id" IS NOT NULL);


--
-- Name: attendance_register_workspace_date_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "attendance_register_workspace_date_idx" ON "public"."attendance_register" USING "btree" ("workspace_id", "date");


--
-- Name: canteen_cover_day_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "canteen_cover_day_idx" ON "public"."canteen_cover" USING "btree" ("workspace_id", "student_id", "day", "slot");


--
-- Name: canteen_cover_order_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "canteen_cover_order_idx" ON "public"."canteen_cover" USING "btree" ("order_id");


--
-- Name: canteen_diet_student_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "canteen_diet_student_idx" ON "public"."canteen_diet" USING "btree" ("workspace_id", "student_id");


--
-- Name: canteen_enrolment_student_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "canteen_enrolment_student_idx" ON "public"."canteen_enrolment" USING "btree" ("student_id", "slot");


--
-- Name: canteen_enrolment_workspace_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "canteen_enrolment_workspace_idx" ON "public"."canteen_enrolment" USING "btree" ("workspace_id", "from_day");


--
-- Name: canteen_event_day_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "canteen_event_day_idx" ON "public"."canteen_event" USING "btree" ("workspace_id", "day");


--
-- Name: canteen_event_kind_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "canteen_event_kind_idx" ON "public"."canteen_event" USING "btree" ("workspace_id", "kind", "seq");


--
-- Name: canteen_event_workspace_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "canteen_event_workspace_idx" ON "public"."canteen_event" USING "btree" ("workspace_id", "seq");


--
-- Name: canteen_item_workspace_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "canteen_item_workspace_idx" ON "public"."canteen_item" USING "btree" ("workspace_id", "slot");


--
-- Name: canteen_ledger_day_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "canteen_ledger_day_idx" ON "public"."canteen_ledger" USING "btree" ("workspace_id", "day");


--
-- Name: canteen_ledger_enrolment_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "canteen_ledger_enrolment_idx" ON "public"."canteen_ledger" USING "btree" ("enrolment_id", "kind") WHERE ("enrolment_id" IS NOT NULL);


--
-- Name: canteen_ledger_order_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "canteen_ledger_order_idx" ON "public"."canteen_ledger" USING "btree" ("order_id", "kind") WHERE ("order_id" IS NOT NULL);


--
-- Name: canteen_ledger_request_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "canteen_ledger_request_idx" ON "public"."canteen_ledger" USING "btree" ("workspace_id", "client_request_id") WHERE ("client_request_id" IS NOT NULL);


--
-- Name: canteen_ledger_wallet_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "canteen_ledger_wallet_idx" ON "public"."canteen_ledger" USING "btree" ("wallet_id", "seq");


--
-- Name: canteen_order_day_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "canteen_order_day_idx" ON "public"."canteen_order" USING "btree" ("workspace_id", "day");


--
-- Name: canteen_order_line_order_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "canteen_order_line_order_idx" ON "public"."canteen_order_line" USING "btree" ("order_id");


--
-- Name: canteen_order_number_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "canteen_order_number_idx" ON "public"."canteen_order" USING "btree" ("workspace_id", "number");


--
-- Name: canteen_order_request_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "canteen_order_request_idx" ON "public"."canteen_order" USING "btree" ("workspace_id", "client_request_id") WHERE ("client_request_id" IS NOT NULL);


--
-- Name: canteen_order_student_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "canteen_order_student_idx" ON "public"."canteen_order" USING "btree" ("student_id", "day");


--
-- Name: canteen_plan_workspace_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "canteen_plan_workspace_idx" ON "public"."canteen_plan" USING "btree" ("workspace_id");


--
-- Name: canteen_wallet_student_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "canteen_wallet_student_idx" ON "public"."canteen_wallet" USING "btree" ("workspace_id", "student_id");


--
-- Name: card_access_zone_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "card_access_zone_idx" ON "public"."card_access" USING "btree" ("credential_id", "zone_id");


--
-- Name: card_credential_number_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "card_credential_number_idx" ON "public"."card_credential" USING "btree" ("workspace_id", "number");


--
-- Name: card_credential_staff_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "card_credential_staff_idx" ON "public"."card_credential" USING "btree" ("staff_id") WHERE (("status" = 'active'::"text") AND ("staff_id" IS NOT NULL));


--
-- Name: card_credential_student_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "card_credential_student_idx" ON "public"."card_credential" USING "btree" ("student_id") WHERE (("status" = 'active'::"text") AND ("student_id" IS NOT NULL));


--
-- Name: card_credential_workspace_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "card_credential_workspace_idx" ON "public"."card_credential" USING "btree" ("workspace_id", "number");


--
-- Name: card_event_kind_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "card_event_kind_idx" ON "public"."card_event" USING "btree" ("workspace_id", "kind", "seq");


--
-- Name: card_event_workspace_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "card_event_workspace_idx" ON "public"."card_event" USING "btree" ("workspace_id", "seq");


--
-- Name: card_scan_day_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "card_scan_day_idx" ON "public"."card_scan" USING "btree" ("workspace_id", "day");


--
-- Name: card_scan_workspace_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "card_scan_workspace_idx" ON "public"."card_scan" USING "btree" ("workspace_id", "seq");


--
-- Name: card_template_workspace_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "card_template_workspace_idx" ON "public"."card_template" USING "btree" ("workspace_id");


--
-- Name: card_zone_name_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "card_zone_name_idx" ON "public"."card_zone" USING "btree" ("workspace_id", "lower"("name"));


--
-- Name: certificate_code_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "certificate_code_idx" ON "public"."certificate" USING "btree" ("verification_code") WHERE ("verification_code" IS NOT NULL);


--
-- Name: certificate_number_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "certificate_number_idx" ON "public"."certificate" USING "btree" ("workspace_id", "number") WHERE ("number" IS NOT NULL);


--
-- Name: certificate_register_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "certificate_register_idx" ON "public"."certificate" USING "btree" ("workspace_id", "status", "created_at");


--
-- Name: certificate_replaces_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "certificate_replaces_idx" ON "public"."certificate" USING "btree" ("replaces_id") WHERE ("replaces_id" IS NOT NULL);


--
-- Name: certificate_request_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "certificate_request_idx" ON "public"."certificate" USING "btree" ("request_id");


--
-- Name: certificate_student_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "certificate_student_idx" ON "public"."certificate" USING "btree" ("student_id");


--
-- Name: certificate_template_name_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "certificate_template_name_idx" ON "public"."certificate_template" USING "btree" ("workspace_id", "lower"("name"));


--
-- Name: certificate_template_version_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "certificate_template_version_idx" ON "public"."certificate_template_version" USING "btree" ("template_id", "version");


--
-- Name: class_section_class_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "class_section_class_idx" ON "public"."class_section" USING "btree" ("class_id");


--
-- Name: class_section_name_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "class_section_name_idx" ON "public"."class_section" USING "btree" ("class_id", "lower"("name"));


--
-- Name: conversation_message_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "conversation_message_idx" ON "public"."conversation_message" USING "btree" ("conversation_id", "created_at");


--
-- Name: conversation_student_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "conversation_student_idx" ON "public"."conversation" USING "btree" ("student_id");


--
-- Name: conversation_workspace_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "conversation_workspace_idx" ON "public"."conversation" USING "btree" ("workspace_id", "last_message_at");


--
-- Name: data_export_workspace_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "data_export_workspace_idx" ON "public"."data_export" USING "btree" ("workspace_id", "created_at");


--
-- Name: data_import_file_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "data_import_file_idx" ON "public"."data_import" USING "btree" ("workspace_id", "kind", "checksum");


--
-- Name: data_import_workspace_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "data_import_workspace_idx" ON "public"."data_import" USING "btree" ("workspace_id", "created_at");


--
-- Name: data_restore_check_workspace_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "data_restore_check_workspace_idx" ON "public"."data_restore_check" USING "btree" ("workspace_id", "created_at");


--
-- Name: exam_mark_pk; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "exam_mark_pk" ON "public"."exam_mark" USING "btree" ("paper_id", "student_id");


--
-- Name: exam_mark_student_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "exam_mark_student_idx" ON "public"."exam_mark" USING "btree" ("student_id");


--
-- Name: exam_name_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "exam_name_idx" ON "public"."exam" USING "btree" ("class_id", "academic_year_id", "lower"("name"));


--
-- Name: exam_paper_exam_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "exam_paper_exam_idx" ON "public"."exam_paper" USING "btree" ("exam_id");


--
-- Name: exam_paper_subject_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "exam_paper_subject_idx" ON "public"."exam_paper" USING "btree" ("exam_id", "subject_id");


--
-- Name: exam_student_pk; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "exam_student_pk" ON "public"."exam_student" USING "btree" ("exam_id", "student_id");


--
-- Name: exam_student_student_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "exam_student_student_idx" ON "public"."exam_student" USING "btree" ("student_id");


--
-- Name: exam_workspace_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "exam_workspace_idx" ON "public"."exam" USING "btree" ("workspace_id", "class_id");


--
-- Name: exam_year_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "exam_year_idx" ON "public"."exam" USING "btree" ("academic_year_id");


--
-- Name: fee_charge_due_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "fee_charge_due_idx" ON "public"."fee_charge" USING "btree" ("workspace_id", "due_date");


--
-- Name: fee_charge_item_student_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "fee_charge_item_student_idx" ON "public"."fee_charge" USING "btree" ("fee_item_id", "student_id") WHERE ("fee_item_id" IS NOT NULL);


--
-- Name: fee_charge_student_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "fee_charge_student_idx" ON "public"."fee_charge" USING "btree" ("student_id");


--
-- Name: fee_item_class_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "fee_item_class_idx" ON "public"."fee_item" USING "btree" ("class_id");


--
-- Name: fee_item_name_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "fee_item_name_idx" ON "public"."fee_item" USING "btree" ("workspace_id", COALESCE("class_id", ''::"text"), "lower"("name"));


--
-- Name: fee_item_workspace_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "fee_item_workspace_idx" ON "public"."fee_item" USING "btree" ("workspace_id");


--
-- Name: fee_payment_client_request_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "fee_payment_client_request_idx" ON "public"."fee_payment" USING "btree" ("workspace_id", "client_request_id") WHERE ("client_request_id" IS NOT NULL);


--
-- Name: fee_payment_line_charge_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "fee_payment_line_charge_idx" ON "public"."fee_payment_line" USING "btree" ("charge_id");


--
-- Name: fee_payment_line_payment_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "fee_payment_line_payment_idx" ON "public"."fee_payment_line" USING "btree" ("payment_id");


--
-- Name: fee_payment_paid_on_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "fee_payment_paid_on_idx" ON "public"."fee_payment" USING "btree" ("workspace_id", "paid_on");


--
-- Name: fee_payment_receipt_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "fee_payment_receipt_idx" ON "public"."fee_payment" USING "btree" ("workspace_id", "receipt_number");


--
-- Name: fee_payment_student_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "fee_payment_student_idx" ON "public"."fee_payment" USING "btree" ("student_id");


--
-- Name: fee_refund_payment_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "fee_refund_payment_idx" ON "public"."fee_refund" USING "btree" ("payment_id");


--
-- Name: fee_refund_workspace_status_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "fee_refund_workspace_status_idx" ON "public"."fee_refund" USING "btree" ("workspace_id", "status");


--
-- Name: form_recipient_person_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "form_recipient_person_idx" ON "public"."form_recipient" USING "btree" ("form_id", "student_id");


--
-- Name: form_response_expiry_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "form_response_expiry_idx" ON "public"."form_response" USING "btree" ("expires_at");


--
-- Name: form_response_form_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "form_response_form_idx" ON "public"."form_response" USING "btree" ("form_id", "submitted_at");


--
-- Name: form_response_recipient_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "form_response_recipient_idx" ON "public"."form_response" USING "btree" ("recipient_id") WHERE ("recipient_id" IS NOT NULL);


--
-- Name: form_version_number_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "form_version_number_idx" ON "public"."form_version" USING "btree" ("form_id", "number");


--
-- Name: form_workspace_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "form_workspace_idx" ON "public"."form" USING "btree" ("workspace_id", "updated_at");


--
-- Name: gate_appointment_day_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "gate_appointment_day_idx" ON "public"."gate_appointment" USING "btree" ("workspace_id", "expected_on");


--
-- Name: gate_appointment_pass_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "gate_appointment_pass_idx" ON "public"."gate_appointment" USING "btree" ("workspace_id", "pass_hash");


--
-- Name: gate_event_kind_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "gate_event_kind_idx" ON "public"."gate_event" USING "btree" ("workspace_id", "kind", "seq");


--
-- Name: gate_event_workspace_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "gate_event_workspace_idx" ON "public"."gate_event" USING "btree" ("workspace_id", "seq");


--
-- Name: gate_pickup_permission_student_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "gate_pickup_permission_student_idx" ON "public"."gate_pickup_permission" USING "btree" ("student_id");


--
-- Name: gate_pickup_permission_workspace_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "gate_pickup_permission_workspace_idx" ON "public"."gate_pickup_permission" USING "btree" ("workspace_id");


--
-- Name: gate_release_day_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "gate_release_day_idx" ON "public"."gate_release" USING "btree" ("workspace_id", "day");


--
-- Name: gate_release_open_hold_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "gate_release_open_hold_idx" ON "public"."gate_release" USING "btree" ("student_id", "day") WHERE ("outcome" = 'held'::"text");


--
-- Name: gate_release_out_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "gate_release_out_idx" ON "public"."gate_release" USING "btree" ("student_id", "day") WHERE (("outcome" = 'released'::"text") AND ("returned_at" IS NULL));


--
-- Name: gate_release_student_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "gate_release_student_idx" ON "public"."gate_release" USING "btree" ("student_id", "day");


--
-- Name: gate_visit_appointment_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "gate_visit_appointment_idx" ON "public"."gate_visit" USING "btree" ("appointment_id") WHERE ("appointment_id" IS NOT NULL);


--
-- Name: gate_visit_badge_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "gate_visit_badge_idx" ON "public"."gate_visit" USING "btree" ("workspace_id", "upper"("badge_no")) WHERE (("left_at" IS NULL) AND ("badge_no" <> ''::"text"));


--
-- Name: gate_visit_workspace_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "gate_visit_workspace_idx" ON "public"."gate_visit" USING "btree" ("workspace_id", "arrived_at");


--
-- Name: guardian_student_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "guardian_student_idx" ON "public"."guardian" USING "btree" ("student_id");


--
-- Name: homework_assignment_class_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "homework_assignment_class_idx" ON "public"."homework_assignment" USING "btree" ("class_id");


--
-- Name: homework_assignment_subject_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "homework_assignment_subject_idx" ON "public"."homework_assignment" USING "btree" ("subject_id");


--
-- Name: homework_assignment_workspace_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "homework_assignment_workspace_idx" ON "public"."homework_assignment" USING "btree" ("workspace_id", "due_on");


--
-- Name: homework_submission_assignment_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "homework_submission_assignment_idx" ON "public"."homework_submission" USING "btree" ("assignment_id", "student_id");


--
-- Name: homework_submission_student_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "homework_submission_student_idx" ON "public"."homework_submission" USING "btree" ("student_id");


--
-- Name: homework_submission_workspace_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "homework_submission_workspace_idx" ON "public"."homework_submission" USING "btree" ("workspace_id");


--
-- Name: hostel_allocation_open_bed_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "hostel_allocation_open_bed_idx" ON "public"."hostel_allocation" USING "btree" ("bed_id") WHERE ("ended_on" IS NULL);


--
-- Name: hostel_allocation_open_student_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "hostel_allocation_open_student_idx" ON "public"."hostel_allocation" USING "btree" ("student_id") WHERE ("ended_on" IS NULL);


--
-- Name: hostel_allocation_student_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "hostel_allocation_student_idx" ON "public"."hostel_allocation" USING "btree" ("student_id");


--
-- Name: hostel_allocation_workspace_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "hostel_allocation_workspace_idx" ON "public"."hostel_allocation" USING "btree" ("workspace_id");


--
-- Name: hostel_bed_label_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "hostel_bed_label_idx" ON "public"."hostel_bed" USING "btree" ("room_id", "upper"("label"));


--
-- Name: hostel_bed_workspace_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "hostel_bed_workspace_idx" ON "public"."hostel_bed" USING "btree" ("workspace_id");


--
-- Name: hostel_building_code_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "hostel_building_code_idx" ON "public"."hostel_building" USING "btree" ("workspace_id", "upper"("code"));


--
-- Name: hostel_building_workspace_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "hostel_building_workspace_idx" ON "public"."hostel_building" USING "btree" ("workspace_id");


--
-- Name: hostel_leave_student_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "hostel_leave_student_idx" ON "public"."hostel_leave" USING "btree" ("student_id", "leaves_on");


--
-- Name: hostel_leave_workspace_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "hostel_leave_workspace_idx" ON "public"."hostel_leave" USING "btree" ("workspace_id", "status");


--
-- Name: hostel_roll_call_night_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "hostel_roll_call_night_idx" ON "public"."hostel_roll_call" USING "btree" ("workspace_id", "night");


--
-- Name: hostel_roll_call_resident_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "hostel_roll_call_resident_idx" ON "public"."hostel_roll_call" USING "btree" ("student_id", "night");


--
-- Name: hostel_room_label_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "hostel_room_label_idx" ON "public"."hostel_room" USING "btree" ("building_id", "upper"("label"));


--
-- Name: hostel_room_workspace_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "hostel_room_workspace_idx" ON "public"."hostel_room" USING "btree" ("workspace_id");


--
-- Name: integration_audit_workspace_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "integration_audit_workspace_idx" ON "public"."integration_audit" USING "btree" ("workspace_id", "created_at");


--
-- Name: integration_client_key_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "integration_client_key_idx" ON "public"."integration_client" USING "btree" ("key_hash");


--
-- Name: integration_client_previous_key_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "integration_client_previous_key_idx" ON "public"."integration_client" USING "btree" ("previous_key_hash") WHERE ("previous_key_hash" IS NOT NULL);


--
-- Name: integration_client_workspace_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "integration_client_workspace_idx" ON "public"."integration_client" USING "btree" ("workspace_id");


--
-- Name: integration_delivery_due_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "integration_delivery_due_idx" ON "public"."integration_delivery" USING "btree" ("next_attempt_at") WHERE ("status" = 'pending'::"text");


--
-- Name: integration_delivery_event_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "integration_delivery_event_idx" ON "public"."integration_delivery" USING "btree" ("webhook_id", "event_id") WHERE ("resend_of" IS NULL);


--
-- Name: integration_delivery_recent_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "integration_delivery_recent_idx" ON "public"."integration_delivery" USING "btree" ("workspace_id", "created_at");


--
-- Name: integration_delivery_webhook_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "integration_delivery_webhook_idx" ON "public"."integration_delivery" USING "btree" ("webhook_id", "created_at");


--
-- Name: integration_webhook_name_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "integration_webhook_name_idx" ON "public"."integration_webhook" USING "btree" ("workspace_id", "lower"("name"));


--
-- Name: integration_webhook_workspace_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "integration_webhook_workspace_idx" ON "public"."integration_webhook" USING "btree" ("workspace_id");


--
-- Name: leave_entitlement_person_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "leave_entitlement_person_idx" ON "public"."leave_entitlement" USING "btree" ("staff_id", "type_id", "year");


--
-- Name: leave_entitlement_workspace_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "leave_entitlement_workspace_idx" ON "public"."leave_entitlement" USING "btree" ("workspace_id");


--
-- Name: leave_request_staff_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "leave_request_staff_idx" ON "public"."leave_request" USING "btree" ("staff_id", "from_date");


--
-- Name: leave_request_workspace_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "leave_request_workspace_idx" ON "public"."leave_request" USING "btree" ("workspace_id", "status");


--
-- Name: leave_type_workspace_name_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "leave_type_workspace_name_idx" ON "public"."leave_type" USING "btree" ("workspace_id", "name");


--
-- Name: library_book_title_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "library_book_title_idx" ON "public"."library_book" USING "btree" ("workspace_id", "lower"("title"));


--
-- Name: library_book_workspace_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "library_book_workspace_idx" ON "public"."library_book" USING "btree" ("workspace_id", "position");


--
-- Name: library_loan_book_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "library_loan_book_idx" ON "public"."library_loan" USING "btree" ("book_id");


--
-- Name: library_loan_open_staff_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "library_loan_open_staff_idx" ON "public"."library_loan" USING "btree" ("book_id", "staff_id") WHERE (("returned_on" IS NULL) AND ("staff_id" IS NOT NULL));


--
-- Name: library_loan_open_student_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "library_loan_open_student_idx" ON "public"."library_loan" USING "btree" ("book_id", "student_id") WHERE (("returned_on" IS NULL) AND ("student_id" IS NOT NULL));


--
-- Name: library_loan_staff_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "library_loan_staff_idx" ON "public"."library_loan" USING "btree" ("staff_id");


--
-- Name: library_loan_student_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "library_loan_student_idx" ON "public"."library_loan" USING "btree" ("student_id");


--
-- Name: library_loan_workspace_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "library_loan_workspace_idx" ON "public"."library_loan" USING "btree" ("workspace_id", "issued_on");


--
-- Name: message_delivery_recipient_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "message_delivery_recipient_idx" ON "public"."message_delivery" USING "btree" ("message_id", "recipient_user_id", "channel");


--
-- Name: message_delivery_user_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "message_delivery_user_idx" ON "public"."message_delivery" USING "btree" ("recipient_user_id", "message_id");


--
-- Name: notice_workspace_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "notice_workspace_idx" ON "public"."notice" USING "btree" ("workspace_id", "published_at");


--
-- Name: paper_blueprint_name_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "paper_blueprint_name_idx" ON "public"."paper_blueprint" USING "btree" ("workspace_id", "subject_id", "lower"("name"));


--
-- Name: paper_blueprint_workspace_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "paper_blueprint_workspace_idx" ON "public"."paper_blueprint" USING "btree" ("workspace_id", "subject_id");


--
-- Name: paper_draw_blueprint_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "paper_draw_blueprint_idx" ON "public"."paper_draw" USING "btree" ("blueprint_id");


--
-- Name: paper_draw_question_pk; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "paper_draw_question_pk" ON "public"."paper_draw_question" USING "btree" ("draw_id", "position");


--
-- Name: paper_draw_question_version_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "paper_draw_question_version_idx" ON "public"."paper_draw_question" USING "btree" ("question_version_id");


--
-- Name: paper_draw_workspace_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "paper_draw_workspace_idx" ON "public"."paper_draw" USING "btree" ("workspace_id", "created_at");


--
-- Name: passkey_credentialID_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "passkey_credentialID_idx" ON "public"."passkey" USING "btree" ("credential_id");


--
-- Name: passkey_userId_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "passkey_userId_idx" ON "public"."passkey" USING "btree" ("user_id");


--
-- Name: pay_run_period_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "pay_run_period_idx" ON "public"."pay_run" USING "btree" ("workspace_id", "year", "month");


--
-- Name: pay_run_workspace_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "pay_run_workspace_idx" ON "public"."pay_run" USING "btree" ("workspace_id", "status");


--
-- Name: payslip_line_slip_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "payslip_line_slip_idx" ON "public"."payslip_line" USING "btree" ("slip_id");


--
-- Name: payslip_run_person_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "payslip_run_person_idx" ON "public"."payslip" USING "btree" ("run_id", "staff_id");


--
-- Name: payslip_staff_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "payslip_staff_idx" ON "public"."payslip" USING "btree" ("staff_id");


--
-- Name: period_name_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "period_name_idx" ON "public"."period" USING "btree" ("workspace_id", "lower"("name"));


--
-- Name: period_workspace_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "period_workspace_idx" ON "public"."period" USING "btree" ("workspace_id");


--
-- Name: question_event_question_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "question_event_question_idx" ON "public"."question_event" USING "btree" ("question_id", "at");


--
-- Name: question_version_approved_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "question_version_approved_idx" ON "public"."question_version" USING "btree" ("question_id") WHERE ("status" = 'approved'::"text");


--
-- Name: question_version_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "question_version_idx" ON "public"."question_version" USING "btree" ("question_id", "version");


--
-- Name: question_version_open_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "question_version_open_idx" ON "public"."question_version" USING "btree" ("question_id") WHERE ("status" = ANY (ARRAY['draft'::"text", 'in-review'::"text"]));


--
-- Name: question_workspace_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "question_workspace_idx" ON "public"."question" USING "btree" ("workspace_id", "subject_id");


--
-- Name: record_activity_target_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "record_activity_target_idx" ON "public"."record_activity" USING "btree" ("workspace_id", "target_type", "target_id", "created_at");


--
-- Name: record_file_target_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "record_file_target_idx" ON "public"."record_file" USING "btree" ("workspace_id", "target_type", "target_id");


--
-- Name: record_meeting_target_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "record_meeting_target_idx" ON "public"."record_meeting" USING "btree" ("workspace_id", "target_type", "target_id");


--
-- Name: record_note_target_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "record_note_target_idx" ON "public"."record_note" USING "btree" ("workspace_id", "target_type", "target_id", "created_at");


--
-- Name: record_task_assignee_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "record_task_assignee_idx" ON "public"."record_task" USING "btree" ("workspace_id", "assignee_id", "status");


--
-- Name: record_task_target_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "record_task_target_idx" ON "public"."record_task" USING "btree" ("workspace_id", "target_type", "target_id");


--
-- Name: reimbursement_staff_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "reimbursement_staff_idx" ON "public"."reimbursement" USING "btree" ("staff_id");


--
-- Name: reimbursement_workspace_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "reimbursement_workspace_idx" ON "public"."reimbursement" USING "btree" ("workspace_id", "status");


--
-- Name: report_release_pk; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "report_release_pk" ON "public"."report_release" USING "btree" ("class_id", "academic_year_id", COALESCE("period_id", ''::"text"));


--
-- Name: report_remark_pk; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "report_remark_pk" ON "public"."report_remark" USING "btree" ("academic_year_id", "student_id", COALESCE("period_id", ''::"text"));


--
-- Name: report_remark_student_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "report_remark_student_idx" ON "public"."report_remark" USING "btree" ("student_id");


--
-- Name: salary_component_structure_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "salary_component_structure_idx" ON "public"."salary_component" USING "btree" ("structure_id");


--
-- Name: salary_structure_staff_effective_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "salary_structure_staff_effective_idx" ON "public"."salary_structure" USING "btree" ("staff_id", "effective_from");


--
-- Name: salary_structure_workspace_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "salary_structure_workspace_idx" ON "public"."salary_structure" USING "btree" ("workspace_id");


--
-- Name: scholarship_adjustment_award_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "scholarship_adjustment_award_idx" ON "public"."scholarship_adjustment" USING "btree" ("award_id");


--
-- Name: scholarship_adjustment_live_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "scholarship_adjustment_live_idx" ON "public"."scholarship_adjustment" USING "btree" ("charge_id") WHERE (("reversed_at" IS NULL) AND ("charge_id" IS NOT NULL));


--
-- Name: scholarship_award_live_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "scholarship_award_live_idx" ON "public"."scholarship_award" USING "btree" ("scheme_id", "student_id") WHERE ("status" = ANY (ARRAY['pending'::"text", 'approved'::"text"]));


--
-- Name: scholarship_award_scheme_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "scholarship_award_scheme_idx" ON "public"."scholarship_award" USING "btree" ("scheme_id");


--
-- Name: scholarship_award_student_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "scholarship_award_student_idx" ON "public"."scholarship_award" USING "btree" ("student_id");


--
-- Name: scholarship_award_workspace_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "scholarship_award_workspace_idx" ON "public"."scholarship_award" USING "btree" ("workspace_id", "status");


--
-- Name: scholarship_scheme_name_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "scholarship_scheme_name_idx" ON "public"."scholarship_scheme" USING "btree" ("workspace_id", "lower"("name"));


--
-- Name: scholarship_scheme_workspace_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "scholarship_scheme_workspace_idx" ON "public"."scholarship_scheme" USING "btree" ("workspace_id");


--
-- Name: school_class_name_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "school_class_name_idx" ON "public"."school_class" USING "btree" ("workspace_id", "lower"("name"));


--
-- Name: school_class_workspace_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "school_class_workspace_idx" ON "public"."school_class" USING "btree" ("workspace_id");


--
-- Name: security_event_workspace_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "security_event_workspace_idx" ON "public"."security_event" USING "btree" ("workspace_id", "created_at");


--
-- Name: service_request_number_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "service_request_number_idx" ON "public"."service_request" USING "btree" ("workspace_id", "number");


--
-- Name: service_request_queue_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "service_request_queue_idx" ON "public"."service_request" USING "btree" ("workspace_id", "status", "due_on");


--
-- Name: service_request_raiser_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "service_request_raiser_idx" ON "public"."service_request" USING "btree" ("workspace_id", "raised_by_user_id");


--
-- Name: service_request_student_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "service_request_student_idx" ON "public"."service_request" USING "btree" ("student_id");


--
-- Name: service_request_update_request_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "service_request_update_request_idx" ON "public"."service_request_update" USING "btree" ("request_id", "created_at");


--
-- Name: session_userId_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "session_userId_idx" ON "public"."session" USING "btree" ("user_id");


--
-- Name: staff_day_person_date_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "staff_day_person_date_idx" ON "public"."staff_day" USING "btree" ("staff_id", "date");


--
-- Name: staff_day_workspace_date_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "staff_day_workspace_date_idx" ON "public"."staff_day" USING "btree" ("workspace_id", "date");


--
-- Name: staff_member_email_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "staff_member_email_idx" ON "public"."staff_member" USING "btree" ("workspace_id", "lower"("email")) WHERE ("email" <> ''::"text");


--
-- Name: staff_member_employee_id_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "staff_member_employee_id_idx" ON "public"."staff_member" USING "btree" ("workspace_id", "lower"("employee_id")) WHERE ("employee_id" IS NOT NULL);


--
-- Name: staff_member_workspace_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "staff_member_workspace_idx" ON "public"."staff_member" USING "btree" ("workspace_id");


--
-- Name: staff_shift_person_day_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "staff_shift_person_day_idx" ON "public"."staff_shift" USING "btree" ("staff_id", "weekday");


--
-- Name: staff_shift_workspace_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "staff_shift_workspace_idx" ON "public"."staff_shift" USING "btree" ("workspace_id");


--
-- Name: student_admission_number_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "student_admission_number_idx" ON "public"."student" USING "btree" ("workspace_id", "lower"("admission_number")) WHERE ("admission_number" IS NOT NULL);


--
-- Name: student_class_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "student_class_idx" ON "public"."student" USING "btree" ("class_id");


--
-- Name: student_workspace_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "student_workspace_idx" ON "public"."student" USING "btree" ("workspace_id");


--
-- Name: student_year_pk; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "student_year_pk" ON "public"."student_year" USING "btree" ("academic_year_id", "student_id");


--
-- Name: student_year_student_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "student_year_student_idx" ON "public"."student_year" USING "btree" ("student_id");


--
-- Name: subject_name_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "subject_name_idx" ON "public"."subject" USING "btree" ("workspace_id", "lower"("name"));


--
-- Name: subject_workspace_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "subject_workspace_idx" ON "public"."subject" USING "btree" ("workspace_id");


--
-- Name: syllabus_coverage_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "syllabus_coverage_idx" ON "public"."syllabus_coverage" USING "btree" ("syllabus_id", COALESCE("section_id", ''::"text"), "lineage");


--
-- Name: syllabus_scope_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "syllabus_scope_idx" ON "public"."syllabus" USING "btree" ("academic_year_id", "class_id", "subject_id");


--
-- Name: syllabus_topic_lineage_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "syllabus_topic_lineage_idx" ON "public"."syllabus_topic" USING "btree" ("version_id", "lineage");


--
-- Name: syllabus_topic_order_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "syllabus_topic_order_idx" ON "public"."syllabus_topic" USING "btree" ("version_id", "position");


--
-- Name: syllabus_version_draft_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "syllabus_version_draft_idx" ON "public"."syllabus_version" USING "btree" ("syllabus_id") WHERE ("status" = 'draft'::"text");


--
-- Name: syllabus_version_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "syllabus_version_idx" ON "public"."syllabus_version" USING "btree" ("syllabus_id", "version");


--
-- Name: syllabus_version_published_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "syllabus_version_published_idx" ON "public"."syllabus_version" USING "btree" ("syllabus_id") WHERE ("status" = 'published'::"text");


--
-- Name: syllabus_workspace_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "syllabus_workspace_idx" ON "public"."syllabus" USING "btree" ("workspace_id", "academic_year_id");


--
-- Name: timetable_cover_cell_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "timetable_cover_cell_idx" ON "public"."timetable_cover" USING "btree" ("class_id", COALESCE("section_id", ''::"text"), "period_id", "date");


--
-- Name: timetable_cover_period_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "timetable_cover_period_idx" ON "public"."timetable_cover" USING "btree" ("period_id");


--
-- Name: timetable_cover_substitute_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "timetable_cover_substitute_idx" ON "public"."timetable_cover" USING "btree" ("substitute_id", "period_id", "date");


--
-- Name: timetable_cover_workspace_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "timetable_cover_workspace_idx" ON "public"."timetable_cover" USING "btree" ("workspace_id", "date");


--
-- Name: timetable_entry_period_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "timetable_entry_period_idx" ON "public"."timetable_entry" USING "btree" ("period_id");


--
-- Name: timetable_entry_slot_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "timetable_entry_slot_idx" ON "public"."timetable_entry" USING "btree" ("class_id", COALESCE("section_id", ''::"text"), "day", "period_id");


--
-- Name: timetable_entry_subject_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "timetable_entry_subject_idx" ON "public"."timetable_entry" USING "btree" ("subject_id");


--
-- Name: timetable_entry_teacher_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "timetable_entry_teacher_idx" ON "public"."timetable_entry" USING "btree" ("teacher_id", "day", "period_id") WHERE ("teacher_id" IS NOT NULL);


--
-- Name: timetable_entry_workspace_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "timetable_entry_workspace_idx" ON "public"."timetable_entry" USING "btree" ("workspace_id");


--
-- Name: transport_allocation_route_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "transport_allocation_route_idx" ON "public"."transport_allocation" USING "btree" ("route_id");


--
-- Name: transport_allocation_seat_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "transport_allocation_seat_idx" ON "public"."transport_allocation" USING "btree" ("route_id", "student_id");


--
-- Name: transport_allocation_student_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "transport_allocation_student_idx" ON "public"."transport_allocation" USING "btree" ("student_id");


--
-- Name: transport_allocation_workspace_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "transport_allocation_workspace_idx" ON "public"."transport_allocation" USING "btree" ("workspace_id");


--
-- Name: transport_boarding_trip_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "transport_boarding_trip_idx" ON "public"."transport_boarding" USING "btree" ("route_id", "student_id", "day", "direction");


--
-- Name: transport_boarding_workspace_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "transport_boarding_workspace_idx" ON "public"."transport_boarding" USING "btree" ("workspace_id", "day");


--
-- Name: transport_route_code_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "transport_route_code_idx" ON "public"."transport_route" USING "btree" ("workspace_id", "upper"("code"));


--
-- Name: transport_route_vehicle_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "transport_route_vehicle_idx" ON "public"."transport_route" USING "btree" ("vehicle_id");


--
-- Name: transport_route_workspace_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "transport_route_workspace_idx" ON "public"."transport_route" USING "btree" ("workspace_id");


--
-- Name: transport_stop_route_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "transport_stop_route_idx" ON "public"."transport_stop" USING "btree" ("route_id", "position");


--
-- Name: transport_stop_workspace_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "transport_stop_workspace_idx" ON "public"."transport_stop" USING "btree" ("workspace_id");


--
-- Name: transport_vehicle_plate_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "transport_vehicle_plate_idx" ON "public"."transport_vehicle" USING "btree" ("workspace_id", "upper"("registration_number"));


--
-- Name: transport_vehicle_workspace_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "transport_vehicle_workspace_idx" ON "public"."transport_vehicle" USING "btree" ("workspace_id");


--
-- Name: twoFactor_secret_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "twoFactor_secret_idx" ON "public"."two_factor" USING "btree" ("secret");


--
-- Name: twoFactor_userId_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "twoFactor_userId_idx" ON "public"."two_factor" USING "btree" ("user_id");


--
-- Name: verification_identifier_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "verification_identifier_idx" ON "public"."verification" USING "btree" ("identifier");


--
-- Name: workflow_case_requester_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "workflow_case_requester_idx" ON "public"."workflow_case" USING "btree" ("requested_by_id");


--
-- Name: workflow_case_workspace_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "workflow_case_workspace_idx" ON "public"."workflow_case" USING "btree" ("workspace_id", "state", "updated_at");


--
-- Name: workflow_event_case_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "workflow_event_case_idx" ON "public"."workflow_event" USING "btree" ("case_id", "created_at");


--
-- Name: workflow_event_decision_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "workflow_event_decision_idx" ON "public"."workflow_event" USING "btree" ("case_id", "step") WHERE ("kind" = ANY (ARRAY['approved'::"text", 'rejected'::"text"]));


--
-- Name: workflow_event_escalation_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "workflow_event_escalation_idx" ON "public"."workflow_event" USING "btree" ("case_id", "step", "round", "escalation_no") WHERE ("kind" = 'escalated'::"text");


--
-- Name: workflow_event_stall_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "workflow_event_stall_idx" ON "public"."workflow_event" USING "btree" ("case_id", "step", "round") WHERE ("kind" = 'stalled'::"text");


--
-- Name: workflow_flow_name_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "workflow_flow_name_idx" ON "public"."workflow_flow" USING "btree" ("workspace_id", "lower"("name"));


--
-- Name: workspace_invitation_email_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "workspace_invitation_email_idx" ON "public"."workspace_invitation" USING "btree" ("workspace_id", "email");


--
-- Name: workspace_member_pair_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "workspace_member_pair_idx" ON "public"."workspace_member" USING "btree" ("workspace_id", "user_id");


--
-- Name: workspace_member_user_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "workspace_member_user_idx" ON "public"."workspace_member" USING "btree" ("user_id");


--
-- Name: workspace_member_workspace_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "workspace_member_workspace_idx" ON "public"."workspace_member" USING "btree" ("workspace_id");


--
-- Name: workspace_subdomain_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX "workspace_subdomain_idx" ON "public"."workspace" USING "btree" ("subdomain") WHERE ("subdomain" <> ''::"text");


--
-- Name: workspace_user_idx; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX "workspace_user_idx" ON "public"."workspace" USING "btree" ("user_id");


--
-- Name: academic_calendar_event academic_calendar_event_academic_year_id_academic_year_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."academic_calendar_event"
    ADD CONSTRAINT "academic_calendar_event_academic_year_id_academic_year_id_fk" FOREIGN KEY ("academic_year_id") REFERENCES "public"."academic_year"("id") ON DELETE CASCADE;


--
-- Name: academic_period academic_period_academic_year_id_academic_year_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."academic_period"
    ADD CONSTRAINT "academic_period_academic_year_id_academic_year_id_fk" FOREIGN KEY ("academic_year_id") REFERENCES "public"."academic_year"("id") ON DELETE CASCADE;


--
-- Name: academic_year_event academic_year_event_academic_year_id_academic_year_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."academic_year_event"
    ADD CONSTRAINT "academic_year_event_academic_year_id_academic_year_id_fk" FOREIGN KEY ("academic_year_id") REFERENCES "public"."academic_year"("id") ON DELETE CASCADE;


--
-- Name: academic_year_event academic_year_event_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."academic_year_event"
    ADD CONSTRAINT "academic_year_event_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: academic_year academic_year_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."academic_year"
    ADD CONSTRAINT "academic_year_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: account account_user_id_user_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."account"
    ADD CONSTRAINT "account_user_id_user_id_fk" FOREIGN KEY ("user_id") REFERENCES "public"."user"("id") ON DELETE CASCADE;


--
-- Name: ai_message ai_message_thread_id_ai_thread_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."ai_message"
    ADD CONSTRAINT "ai_message_thread_id_ai_thread_id_fk" FOREIGN KEY ("thread_id") REFERENCES "public"."ai_thread"("id") ON DELETE CASCADE;


--
-- Name: ai_thread ai_thread_user_id_user_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."ai_thread"
    ADD CONSTRAINT "ai_thread_user_id_user_id_fk" FOREIGN KEY ("user_id") REFERENCES "public"."user"("id") ON DELETE CASCADE;


--
-- Name: applicant applicant_class_id_school_class_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."applicant"
    ADD CONSTRAINT "applicant_class_id_school_class_id_fk" FOREIGN KEY ("class_id") REFERENCES "public"."school_class"("id") ON DELETE SET NULL;


--
-- Name: applicant_document applicant_document_applicant_id_applicant_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."applicant_document"
    ADD CONSTRAINT "applicant_document_applicant_id_applicant_id_fk" FOREIGN KEY ("applicant_id") REFERENCES "public"."applicant"("id") ON DELETE CASCADE;


--
-- Name: applicant applicant_offer_section_id_class_section_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."applicant"
    ADD CONSTRAINT "applicant_offer_section_id_class_section_id_fk" FOREIGN KEY ("offer_section_id") REFERENCES "public"."class_section"("id") ON DELETE SET NULL;


--
-- Name: applicant applicant_student_id_student_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."applicant"
    ADD CONSTRAINT "applicant_student_id_student_id_fk" FOREIGN KEY ("student_id") REFERENCES "public"."student"("id") ON DELETE SET NULL;


--
-- Name: applicant applicant_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."applicant"
    ADD CONSTRAINT "applicant_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: attendance_correction attendance_correction_class_id_school_class_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."attendance_correction"
    ADD CONSTRAINT "attendance_correction_class_id_school_class_id_fk" FOREIGN KEY ("class_id") REFERENCES "public"."school_class"("id") ON DELETE CASCADE;


--
-- Name: attendance_correction attendance_correction_entry_id_timetable_entry_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."attendance_correction"
    ADD CONSTRAINT "attendance_correction_entry_id_timetable_entry_id_fk" FOREIGN KEY ("entry_id") REFERENCES "public"."timetable_entry"("id") ON DELETE CASCADE;


--
-- Name: attendance_correction attendance_correction_section_id_class_section_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."attendance_correction"
    ADD CONSTRAINT "attendance_correction_section_id_class_section_id_fk" FOREIGN KEY ("section_id") REFERENCES "public"."class_section"("id") ON DELETE CASCADE;


--
-- Name: attendance_correction attendance_correction_student_id_student_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."attendance_correction"
    ADD CONSTRAINT "attendance_correction_student_id_student_id_fk" FOREIGN KEY ("student_id") REFERENCES "public"."student"("id") ON DELETE CASCADE;


--
-- Name: attendance_correction attendance_correction_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."attendance_correction"
    ADD CONSTRAINT "attendance_correction_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: attendance_period_record attendance_period_record_entry_id_timetable_entry_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."attendance_period_record"
    ADD CONSTRAINT "attendance_period_record_entry_id_timetable_entry_id_fk" FOREIGN KEY ("entry_id") REFERENCES "public"."timetable_entry"("id") ON DELETE CASCADE;


--
-- Name: attendance_period_record attendance_period_record_marked_by_id_workspace_member_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."attendance_period_record"
    ADD CONSTRAINT "attendance_period_record_marked_by_id_workspace_member_id_fk" FOREIGN KEY ("marked_by_id") REFERENCES "public"."workspace_member"("id") ON DELETE SET NULL;


--
-- Name: attendance_period_record attendance_period_record_student_id_student_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."attendance_period_record"
    ADD CONSTRAINT "attendance_period_record_student_id_student_id_fk" FOREIGN KEY ("student_id") REFERENCES "public"."student"("id") ON DELETE CASCADE;


--
-- Name: attendance_period_record attendance_period_record_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."attendance_period_record"
    ADD CONSTRAINT "attendance_period_record_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: attendance_period_register attendance_period_register_corrected_by_id_workspace_member_id_; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."attendance_period_register"
    ADD CONSTRAINT "attendance_period_register_corrected_by_id_workspace_member_id_" FOREIGN KEY ("corrected_by_id") REFERENCES "public"."workspace_member"("id") ON DELETE SET NULL;


--
-- Name: attendance_period_register attendance_period_register_entry_id_timetable_entry_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."attendance_period_register"
    ADD CONSTRAINT "attendance_period_register_entry_id_timetable_entry_id_fk" FOREIGN KEY ("entry_id") REFERENCES "public"."timetable_entry"("id") ON DELETE CASCADE;


--
-- Name: attendance_period_register attendance_period_register_posted_by_id_workspace_member_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."attendance_period_register"
    ADD CONSTRAINT "attendance_period_register_posted_by_id_workspace_member_id_fk" FOREIGN KEY ("posted_by_id") REFERENCES "public"."workspace_member"("id") ON DELETE SET NULL;


--
-- Name: attendance_period_register attendance_period_register_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."attendance_period_register"
    ADD CONSTRAINT "attendance_period_register_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: attendance_record attendance_record_marked_by_id_workspace_member_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."attendance_record"
    ADD CONSTRAINT "attendance_record_marked_by_id_workspace_member_id_fk" FOREIGN KEY ("marked_by_id") REFERENCES "public"."workspace_member"("id") ON DELETE SET NULL;


--
-- Name: attendance_record attendance_record_student_id_student_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."attendance_record"
    ADD CONSTRAINT "attendance_record_student_id_student_id_fk" FOREIGN KEY ("student_id") REFERENCES "public"."student"("id") ON DELETE CASCADE;


--
-- Name: attendance_record attendance_record_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."attendance_record"
    ADD CONSTRAINT "attendance_record_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: attendance_register attendance_register_class_id_school_class_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."attendance_register"
    ADD CONSTRAINT "attendance_register_class_id_school_class_id_fk" FOREIGN KEY ("class_id") REFERENCES "public"."school_class"("id") ON DELETE CASCADE;


--
-- Name: attendance_register attendance_register_corrected_by_id_workspace_member_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."attendance_register"
    ADD CONSTRAINT "attendance_register_corrected_by_id_workspace_member_id_fk" FOREIGN KEY ("corrected_by_id") REFERENCES "public"."workspace_member"("id") ON DELETE SET NULL;


--
-- Name: attendance_register attendance_register_posted_by_id_workspace_member_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."attendance_register"
    ADD CONSTRAINT "attendance_register_posted_by_id_workspace_member_id_fk" FOREIGN KEY ("posted_by_id") REFERENCES "public"."workspace_member"("id") ON DELETE SET NULL;


--
-- Name: attendance_register attendance_register_section_id_class_section_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."attendance_register"
    ADD CONSTRAINT "attendance_register_section_id_class_section_id_fk" FOREIGN KEY ("section_id") REFERENCES "public"."class_section"("id") ON DELETE CASCADE;


--
-- Name: attendance_register attendance_register_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."attendance_register"
    ADD CONSTRAINT "attendance_register_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: canteen_cover canteen_cover_enrolment_id_canteen_enrolment_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."canteen_cover"
    ADD CONSTRAINT "canteen_cover_enrolment_id_canteen_enrolment_id_fk" FOREIGN KEY ("enrolment_id") REFERENCES "public"."canteen_enrolment"("id") ON DELETE CASCADE;


--
-- Name: canteen_cover canteen_cover_order_id_canteen_order_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."canteen_cover"
    ADD CONSTRAINT "canteen_cover_order_id_canteen_order_id_fk" FOREIGN KEY ("order_id") REFERENCES "public"."canteen_order"("id") ON DELETE CASCADE;


--
-- Name: canteen_cover canteen_cover_student_id_student_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."canteen_cover"
    ADD CONSTRAINT "canteen_cover_student_id_student_id_fk" FOREIGN KEY ("student_id") REFERENCES "public"."student"("id") ON DELETE CASCADE;


--
-- Name: canteen_cover canteen_cover_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."canteen_cover"
    ADD CONSTRAINT "canteen_cover_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: canteen_diet canteen_diet_student_id_student_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."canteen_diet"
    ADD CONSTRAINT "canteen_diet_student_id_student_id_fk" FOREIGN KEY ("student_id") REFERENCES "public"."student"("id") ON DELETE CASCADE;


--
-- Name: canteen_diet canteen_diet_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."canteen_diet"
    ADD CONSTRAINT "canteen_diet_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: canteen_enrolment canteen_enrolment_plan_id_canteen_plan_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."canteen_enrolment"
    ADD CONSTRAINT "canteen_enrolment_plan_id_canteen_plan_id_fk" FOREIGN KEY ("plan_id") REFERENCES "public"."canteen_plan"("id") ON DELETE SET NULL;


--
-- Name: canteen_enrolment canteen_enrolment_student_id_student_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."canteen_enrolment"
    ADD CONSTRAINT "canteen_enrolment_student_id_student_id_fk" FOREIGN KEY ("student_id") REFERENCES "public"."student"("id");


--
-- Name: canteen_enrolment canteen_enrolment_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."canteen_enrolment"
    ADD CONSTRAINT "canteen_enrolment_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: canteen_event canteen_event_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."canteen_event"
    ADD CONSTRAINT "canteen_event_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: canteen_item canteen_item_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."canteen_item"
    ADD CONSTRAINT "canteen_item_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: canteen_ledger canteen_ledger_enrolment_id_canteen_enrolment_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."canteen_ledger"
    ADD CONSTRAINT "canteen_ledger_enrolment_id_canteen_enrolment_id_fk" FOREIGN KEY ("enrolment_id") REFERENCES "public"."canteen_enrolment"("id");


--
-- Name: canteen_ledger canteen_ledger_order_id_canteen_order_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."canteen_ledger"
    ADD CONSTRAINT "canteen_ledger_order_id_canteen_order_id_fk" FOREIGN KEY ("order_id") REFERENCES "public"."canteen_order"("id");


--
-- Name: canteen_ledger canteen_ledger_wallet_id_canteen_wallet_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."canteen_ledger"
    ADD CONSTRAINT "canteen_ledger_wallet_id_canteen_wallet_id_fk" FOREIGN KEY ("wallet_id") REFERENCES "public"."canteen_wallet"("id");


--
-- Name: canteen_ledger canteen_ledger_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."canteen_ledger"
    ADD CONSTRAINT "canteen_ledger_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: canteen_order_counter canteen_order_counter_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."canteen_order_counter"
    ADD CONSTRAINT "canteen_order_counter_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: canteen_order_line canteen_order_line_item_id_canteen_item_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."canteen_order_line"
    ADD CONSTRAINT "canteen_order_line_item_id_canteen_item_id_fk" FOREIGN KEY ("item_id") REFERENCES "public"."canteen_item"("id") ON DELETE SET NULL;


--
-- Name: canteen_order_line canteen_order_line_order_id_canteen_order_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."canteen_order_line"
    ADD CONSTRAINT "canteen_order_line_order_id_canteen_order_id_fk" FOREIGN KEY ("order_id") REFERENCES "public"."canteen_order"("id") ON DELETE CASCADE;


--
-- Name: canteen_order canteen_order_student_id_student_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."canteen_order"
    ADD CONSTRAINT "canteen_order_student_id_student_id_fk" FOREIGN KEY ("student_id") REFERENCES "public"."student"("id") ON DELETE SET NULL;


--
-- Name: canteen_order canteen_order_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."canteen_order"
    ADD CONSTRAINT "canteen_order_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: canteen_plan canteen_plan_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."canteen_plan"
    ADD CONSTRAINT "canteen_plan_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: canteen_wallet canteen_wallet_student_id_student_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."canteen_wallet"
    ADD CONSTRAINT "canteen_wallet_student_id_student_id_fk" FOREIGN KEY ("student_id") REFERENCES "public"."student"("id");


--
-- Name: canteen_wallet canteen_wallet_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."canteen_wallet"
    ADD CONSTRAINT "canteen_wallet_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: card_access card_access_credential_id_card_credential_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."card_access"
    ADD CONSTRAINT "card_access_credential_id_card_credential_id_fk" FOREIGN KEY ("credential_id") REFERENCES "public"."card_credential"("id") ON DELETE CASCADE;


--
-- Name: card_access card_access_zone_id_card_zone_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."card_access"
    ADD CONSTRAINT "card_access_zone_id_card_zone_id_fk" FOREIGN KEY ("zone_id") REFERENCES "public"."card_zone"("id") ON DELETE CASCADE;


--
-- Name: card_counter card_counter_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."card_counter"
    ADD CONSTRAINT "card_counter_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: card_credential card_credential_staff_id_staff_member_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."card_credential"
    ADD CONSTRAINT "card_credential_staff_id_staff_member_id_fk" FOREIGN KEY ("staff_id") REFERENCES "public"."staff_member"("id") ON DELETE SET NULL;


--
-- Name: card_credential card_credential_student_id_student_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."card_credential"
    ADD CONSTRAINT "card_credential_student_id_student_id_fk" FOREIGN KEY ("student_id") REFERENCES "public"."student"("id") ON DELETE SET NULL;


--
-- Name: card_credential card_credential_template_id_card_template_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."card_credential"
    ADD CONSTRAINT "card_credential_template_id_card_template_id_fk" FOREIGN KEY ("template_id") REFERENCES "public"."card_template"("id") ON DELETE SET NULL;


--
-- Name: card_credential card_credential_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."card_credential"
    ADD CONSTRAINT "card_credential_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: card_event card_event_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."card_event"
    ADD CONSTRAINT "card_event_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: card_scan card_scan_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."card_scan"
    ADD CONSTRAINT "card_scan_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: card_template card_template_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."card_template"
    ADD CONSTRAINT "card_template_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: card_zone card_zone_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."card_zone"
    ADD CONSTRAINT "card_zone_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: certificate_counter certificate_counter_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."certificate_counter"
    ADD CONSTRAINT "certificate_counter_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: certificate certificate_replaces_id_certificate_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."certificate"
    ADD CONSTRAINT "certificate_replaces_id_certificate_id_fk" FOREIGN KEY ("replaces_id") REFERENCES "public"."certificate"("id");


--
-- Name: certificate certificate_request_id_service_request_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."certificate"
    ADD CONSTRAINT "certificate_request_id_service_request_id_fk" FOREIGN KEY ("request_id") REFERENCES "public"."service_request"("id") ON DELETE SET NULL;


--
-- Name: certificate certificate_student_id_student_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."certificate"
    ADD CONSTRAINT "certificate_student_id_student_id_fk" FOREIGN KEY ("student_id") REFERENCES "public"."student"("id") ON DELETE SET NULL;


--
-- Name: certificate certificate_template_id_certificate_template_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."certificate"
    ADD CONSTRAINT "certificate_template_id_certificate_template_id_fk" FOREIGN KEY ("template_id") REFERENCES "public"."certificate_template"("id");


--
-- Name: certificate certificate_template_version_id_certificate_template_version_id; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."certificate"
    ADD CONSTRAINT "certificate_template_version_id_certificate_template_version_id" FOREIGN KEY ("template_version_id") REFERENCES "public"."certificate_template_version"("id");


--
-- Name: certificate_template_version certificate_template_version_template_id_certificate_template_i; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."certificate_template_version"
    ADD CONSTRAINT "certificate_template_version_template_id_certificate_template_i" FOREIGN KEY ("template_id") REFERENCES "public"."certificate_template"("id") ON DELETE CASCADE;


--
-- Name: certificate_template_version certificate_template_version_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."certificate_template_version"
    ADD CONSTRAINT "certificate_template_version_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: certificate_template certificate_template_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."certificate_template"
    ADD CONSTRAINT "certificate_template_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: certificate certificate_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."certificate"
    ADD CONSTRAINT "certificate_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: class_section class_section_class_id_school_class_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."class_section"
    ADD CONSTRAINT "class_section_class_id_school_class_id_fk" FOREIGN KEY ("class_id") REFERENCES "public"."school_class"("id") ON DELETE CASCADE;


--
-- Name: class_section class_section_class_teacher_id_workspace_member_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."class_section"
    ADD CONSTRAINT "class_section_class_teacher_id_workspace_member_id_fk" FOREIGN KEY ("class_teacher_id") REFERENCES "public"."workspace_member"("id") ON DELETE SET NULL;


--
-- Name: conversation conversation_created_by_id_workspace_member_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."conversation"
    ADD CONSTRAINT "conversation_created_by_id_workspace_member_id_fk" FOREIGN KEY ("created_by_id") REFERENCES "public"."workspace_member"("id") ON DELETE SET NULL;


--
-- Name: conversation_message conversation_message_conversation_id_conversation_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."conversation_message"
    ADD CONSTRAINT "conversation_message_conversation_id_conversation_id_fk" FOREIGN KEY ("conversation_id") REFERENCES "public"."conversation"("id") ON DELETE CASCADE;


--
-- Name: conversation_reader conversation_reader_conversation_id_conversation_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."conversation_reader"
    ADD CONSTRAINT "conversation_reader_conversation_id_conversation_id_fk" FOREIGN KEY ("conversation_id") REFERENCES "public"."conversation"("id") ON DELETE CASCADE;


--
-- Name: conversation_staff conversation_staff_conversation_id_conversation_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."conversation_staff"
    ADD CONSTRAINT "conversation_staff_conversation_id_conversation_id_fk" FOREIGN KEY ("conversation_id") REFERENCES "public"."conversation"("id") ON DELETE CASCADE;


--
-- Name: conversation_staff conversation_staff_member_id_workspace_member_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."conversation_staff"
    ADD CONSTRAINT "conversation_staff_member_id_workspace_member_id_fk" FOREIGN KEY ("member_id") REFERENCES "public"."workspace_member"("id") ON DELETE CASCADE;


--
-- Name: conversation conversation_student_id_student_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."conversation"
    ADD CONSTRAINT "conversation_student_id_student_id_fk" FOREIGN KEY ("student_id") REFERENCES "public"."student"("id") ON DELETE CASCADE;


--
-- Name: conversation conversation_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."conversation"
    ADD CONSTRAINT "conversation_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: data_export data_export_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."data_export"
    ADD CONSTRAINT "data_export_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: data_import data_import_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."data_import"
    ADD CONSTRAINT "data_import_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: data_restore_check data_restore_check_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."data_restore_check"
    ADD CONSTRAINT "data_restore_check_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: exam exam_academic_year_id_academic_year_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."exam"
    ADD CONSTRAINT "exam_academic_year_id_academic_year_id_fk" FOREIGN KEY ("academic_year_id") REFERENCES "public"."academic_year"("id");


--
-- Name: exam exam_class_id_school_class_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."exam"
    ADD CONSTRAINT "exam_class_id_school_class_id_fk" FOREIGN KEY ("class_id") REFERENCES "public"."school_class"("id") ON DELETE CASCADE;


--
-- Name: exam_mark exam_mark_paper_id_exam_paper_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."exam_mark"
    ADD CONSTRAINT "exam_mark_paper_id_exam_paper_id_fk" FOREIGN KEY ("paper_id") REFERENCES "public"."exam_paper"("id") ON DELETE CASCADE;


--
-- Name: exam_mark exam_mark_student_id_student_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."exam_mark"
    ADD CONSTRAINT "exam_mark_student_id_student_id_fk" FOREIGN KEY ("student_id") REFERENCES "public"."student"("id") ON DELETE CASCADE;


--
-- Name: exam_paper exam_paper_exam_id_exam_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."exam_paper"
    ADD CONSTRAINT "exam_paper_exam_id_exam_id_fk" FOREIGN KEY ("exam_id") REFERENCES "public"."exam"("id") ON DELETE CASCADE;


--
-- Name: exam_paper exam_paper_subject_id_subject_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."exam_paper"
    ADD CONSTRAINT "exam_paper_subject_id_subject_id_fk" FOREIGN KEY ("subject_id") REFERENCES "public"."subject"("id") ON DELETE CASCADE;


--
-- Name: exam_student exam_student_exam_id_exam_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."exam_student"
    ADD CONSTRAINT "exam_student_exam_id_exam_id_fk" FOREIGN KEY ("exam_id") REFERENCES "public"."exam"("id") ON DELETE CASCADE;


--
-- Name: exam_student exam_student_student_id_student_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."exam_student"
    ADD CONSTRAINT "exam_student_student_id_student_id_fk" FOREIGN KEY ("student_id") REFERENCES "public"."student"("id") ON DELETE CASCADE;


--
-- Name: exam exam_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."exam"
    ADD CONSTRAINT "exam_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: fee_charge fee_charge_fee_item_id_fee_item_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."fee_charge"
    ADD CONSTRAINT "fee_charge_fee_item_id_fee_item_id_fk" FOREIGN KEY ("fee_item_id") REFERENCES "public"."fee_item"("id") ON DELETE SET NULL;


--
-- Name: fee_charge fee_charge_student_id_student_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."fee_charge"
    ADD CONSTRAINT "fee_charge_student_id_student_id_fk" FOREIGN KEY ("student_id") REFERENCES "public"."student"("id") ON DELETE CASCADE;


--
-- Name: fee_charge fee_charge_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."fee_charge"
    ADD CONSTRAINT "fee_charge_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: fee_item fee_item_class_id_school_class_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."fee_item"
    ADD CONSTRAINT "fee_item_class_id_school_class_id_fk" FOREIGN KEY ("class_id") REFERENCES "public"."school_class"("id") ON DELETE CASCADE;


--
-- Name: fee_item fee_item_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."fee_item"
    ADD CONSTRAINT "fee_item_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: fee_payment_line fee_payment_line_charge_id_fee_charge_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."fee_payment_line"
    ADD CONSTRAINT "fee_payment_line_charge_id_fee_charge_id_fk" FOREIGN KEY ("charge_id") REFERENCES "public"."fee_charge"("id") ON DELETE SET NULL;


--
-- Name: fee_payment_line fee_payment_line_payment_id_fee_payment_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."fee_payment_line"
    ADD CONSTRAINT "fee_payment_line_payment_id_fee_payment_id_fk" FOREIGN KEY ("payment_id") REFERENCES "public"."fee_payment"("id") ON DELETE CASCADE;


--
-- Name: fee_payment fee_payment_received_by_id_workspace_member_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."fee_payment"
    ADD CONSTRAINT "fee_payment_received_by_id_workspace_member_id_fk" FOREIGN KEY ("received_by_id") REFERENCES "public"."workspace_member"("id") ON DELETE SET NULL;


--
-- Name: fee_payment fee_payment_reconciled_by_id_workspace_member_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."fee_payment"
    ADD CONSTRAINT "fee_payment_reconciled_by_id_workspace_member_id_fk" FOREIGN KEY ("reconciled_by_id") REFERENCES "public"."workspace_member"("id") ON DELETE SET NULL;


--
-- Name: fee_payment fee_payment_student_id_student_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."fee_payment"
    ADD CONSTRAINT "fee_payment_student_id_student_id_fk" FOREIGN KEY ("student_id") REFERENCES "public"."student"("id") ON DELETE SET NULL;


--
-- Name: fee_payment fee_payment_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."fee_payment"
    ADD CONSTRAINT "fee_payment_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: fee_receipt_counter fee_receipt_counter_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."fee_receipt_counter"
    ADD CONSTRAINT "fee_receipt_counter_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: fee_refund fee_refund_decided_by_id_workspace_member_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."fee_refund"
    ADD CONSTRAINT "fee_refund_decided_by_id_workspace_member_id_fk" FOREIGN KEY ("decided_by_id") REFERENCES "public"."workspace_member"("id") ON DELETE SET NULL;


--
-- Name: fee_refund fee_refund_payment_id_fee_payment_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."fee_refund"
    ADD CONSTRAINT "fee_refund_payment_id_fee_payment_id_fk" FOREIGN KEY ("payment_id") REFERENCES "public"."fee_payment"("id") ON DELETE CASCADE;


--
-- Name: fee_refund fee_refund_raised_by_id_workspace_member_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."fee_refund"
    ADD CONSTRAINT "fee_refund_raised_by_id_workspace_member_id_fk" FOREIGN KEY ("raised_by_id") REFERENCES "public"."workspace_member"("id") ON DELETE SET NULL;


--
-- Name: fee_refund fee_refund_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."fee_refund"
    ADD CONSTRAINT "fee_refund_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: form_class form_class_class_id_school_class_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."form_class"
    ADD CONSTRAINT "form_class_class_id_school_class_id_fk" FOREIGN KEY ("class_id") REFERENCES "public"."school_class"("id") ON DELETE CASCADE;


--
-- Name: form_class form_class_form_id_form_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."form_class"
    ADD CONSTRAINT "form_class_form_id_form_id_fk" FOREIGN KEY ("form_id") REFERENCES "public"."form"("id") ON DELETE CASCADE;


--
-- Name: form form_created_by_id_workspace_member_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."form"
    ADD CONSTRAINT "form_created_by_id_workspace_member_id_fk" FOREIGN KEY ("created_by_id") REFERENCES "public"."workspace_member"("id") ON DELETE SET NULL;


--
-- Name: form_recipient form_recipient_form_id_form_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."form_recipient"
    ADD CONSTRAINT "form_recipient_form_id_form_id_fk" FOREIGN KEY ("form_id") REFERENCES "public"."form"("id") ON DELETE CASCADE;


--
-- Name: form_recipient form_recipient_student_id_student_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."form_recipient"
    ADD CONSTRAINT "form_recipient_student_id_student_id_fk" FOREIGN KEY ("student_id") REFERENCES "public"."student"("id") ON DELETE CASCADE;


--
-- Name: form_response form_response_form_id_form_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."form_response"
    ADD CONSTRAINT "form_response_form_id_form_id_fk" FOREIGN KEY ("form_id") REFERENCES "public"."form"("id") ON DELETE CASCADE;


--
-- Name: form_response form_response_recipient_id_form_recipient_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."form_response"
    ADD CONSTRAINT "form_response_recipient_id_form_recipient_id_fk" FOREIGN KEY ("recipient_id") REFERENCES "public"."form_recipient"("id") ON DELETE CASCADE;


--
-- Name: form_response form_response_student_id_student_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."form_response"
    ADD CONSTRAINT "form_response_student_id_student_id_fk" FOREIGN KEY ("student_id") REFERENCES "public"."student"("id") ON DELETE CASCADE;


--
-- Name: form_reviewer form_reviewer_form_id_form_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."form_reviewer"
    ADD CONSTRAINT "form_reviewer_form_id_form_id_fk" FOREIGN KEY ("form_id") REFERENCES "public"."form"("id") ON DELETE CASCADE;


--
-- Name: form_reviewer form_reviewer_member_id_workspace_member_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."form_reviewer"
    ADD CONSTRAINT "form_reviewer_member_id_workspace_member_id_fk" FOREIGN KEY ("member_id") REFERENCES "public"."workspace_member"("id") ON DELETE CASCADE;


--
-- Name: form_version form_version_form_id_form_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."form_version"
    ADD CONSTRAINT "form_version_form_id_form_id_fk" FOREIGN KEY ("form_id") REFERENCES "public"."form"("id") ON DELETE CASCADE;


--
-- Name: form form_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."form"
    ADD CONSTRAINT "form_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: gate_appointment gate_appointment_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."gate_appointment"
    ADD CONSTRAINT "gate_appointment_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: gate_event gate_event_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."gate_event"
    ADD CONSTRAINT "gate_event_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: gate_pickup_permission gate_pickup_permission_guardian_id_guardian_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."gate_pickup_permission"
    ADD CONSTRAINT "gate_pickup_permission_guardian_id_guardian_id_fk" FOREIGN KEY ("guardian_id") REFERENCES "public"."guardian"("id") ON DELETE SET NULL;


--
-- Name: gate_pickup_permission gate_pickup_permission_student_id_student_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."gate_pickup_permission"
    ADD CONSTRAINT "gate_pickup_permission_student_id_student_id_fk" FOREIGN KEY ("student_id") REFERENCES "public"."student"("id") ON DELETE CASCADE;


--
-- Name: gate_pickup_permission gate_pickup_permission_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."gate_pickup_permission"
    ADD CONSTRAINT "gate_pickup_permission_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: gate_release gate_release_permission_id_gate_pickup_permission_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."gate_release"
    ADD CONSTRAINT "gate_release_permission_id_gate_pickup_permission_id_fk" FOREIGN KEY ("permission_id") REFERENCES "public"."gate_pickup_permission"("id") ON DELETE SET NULL;


--
-- Name: gate_release gate_release_student_id_student_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."gate_release"
    ADD CONSTRAINT "gate_release_student_id_student_id_fk" FOREIGN KEY ("student_id") REFERENCES "public"."student"("id") ON DELETE CASCADE;


--
-- Name: gate_release gate_release_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."gate_release"
    ADD CONSTRAINT "gate_release_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: gate_visit gate_visit_appointment_id_gate_appointment_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."gate_visit"
    ADD CONSTRAINT "gate_visit_appointment_id_gate_appointment_id_fk" FOREIGN KEY ("appointment_id") REFERENCES "public"."gate_appointment"("id") ON DELETE SET NULL;


--
-- Name: gate_visit gate_visit_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."gate_visit"
    ADD CONSTRAINT "gate_visit_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: guardian guardian_student_id_student_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."guardian"
    ADD CONSTRAINT "guardian_student_id_student_id_fk" FOREIGN KEY ("student_id") REFERENCES "public"."student"("id") ON DELETE CASCADE;


--
-- Name: homework_assignment homework_assignment_assigned_by_id_workspace_member_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."homework_assignment"
    ADD CONSTRAINT "homework_assignment_assigned_by_id_workspace_member_id_fk" FOREIGN KEY ("assigned_by_id") REFERENCES "public"."workspace_member"("id") ON DELETE SET NULL;


--
-- Name: homework_assignment homework_assignment_class_id_school_class_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."homework_assignment"
    ADD CONSTRAINT "homework_assignment_class_id_school_class_id_fk" FOREIGN KEY ("class_id") REFERENCES "public"."school_class"("id") ON DELETE CASCADE;


--
-- Name: homework_assignment homework_assignment_section_id_class_section_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."homework_assignment"
    ADD CONSTRAINT "homework_assignment_section_id_class_section_id_fk" FOREIGN KEY ("section_id") REFERENCES "public"."class_section"("id") ON DELETE CASCADE;


--
-- Name: homework_assignment homework_assignment_subject_id_subject_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."homework_assignment"
    ADD CONSTRAINT "homework_assignment_subject_id_subject_id_fk" FOREIGN KEY ("subject_id") REFERENCES "public"."subject"("id") ON DELETE CASCADE;


--
-- Name: homework_assignment homework_assignment_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."homework_assignment"
    ADD CONSTRAINT "homework_assignment_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: homework_submission homework_submission_assignment_id_homework_assignment_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."homework_submission"
    ADD CONSTRAINT "homework_submission_assignment_id_homework_assignment_id_fk" FOREIGN KEY ("assignment_id") REFERENCES "public"."homework_assignment"("id") ON DELETE CASCADE;


--
-- Name: homework_submission homework_submission_returned_by_id_workspace_member_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."homework_submission"
    ADD CONSTRAINT "homework_submission_returned_by_id_workspace_member_id_fk" FOREIGN KEY ("returned_by_id") REFERENCES "public"."workspace_member"("id") ON DELETE SET NULL;


--
-- Name: homework_submission homework_submission_student_id_student_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."homework_submission"
    ADD CONSTRAINT "homework_submission_student_id_student_id_fk" FOREIGN KEY ("student_id") REFERENCES "public"."student"("id") ON DELETE CASCADE;


--
-- Name: homework_submission homework_submission_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."homework_submission"
    ADD CONSTRAINT "homework_submission_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: hostel_allocation hostel_allocation_bed_id_hostel_bed_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."hostel_allocation"
    ADD CONSTRAINT "hostel_allocation_bed_id_hostel_bed_id_fk" FOREIGN KEY ("bed_id") REFERENCES "public"."hostel_bed"("id") ON DELETE RESTRICT;


--
-- Name: hostel_allocation hostel_allocation_student_id_student_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."hostel_allocation"
    ADD CONSTRAINT "hostel_allocation_student_id_student_id_fk" FOREIGN KEY ("student_id") REFERENCES "public"."student"("id") ON DELETE CASCADE;


--
-- Name: hostel_allocation hostel_allocation_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."hostel_allocation"
    ADD CONSTRAINT "hostel_allocation_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: hostel_bed hostel_bed_room_id_hostel_room_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."hostel_bed"
    ADD CONSTRAINT "hostel_bed_room_id_hostel_room_id_fk" FOREIGN KEY ("room_id") REFERENCES "public"."hostel_room"("id") ON DELETE CASCADE;


--
-- Name: hostel_bed hostel_bed_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."hostel_bed"
    ADD CONSTRAINT "hostel_bed_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: hostel_building hostel_building_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."hostel_building"
    ADD CONSTRAINT "hostel_building_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: hostel_leave hostel_leave_student_id_student_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."hostel_leave"
    ADD CONSTRAINT "hostel_leave_student_id_student_id_fk" FOREIGN KEY ("student_id") REFERENCES "public"."student"("id") ON DELETE CASCADE;


--
-- Name: hostel_leave hostel_leave_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."hostel_leave"
    ADD CONSTRAINT "hostel_leave_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: hostel_roll_call hostel_roll_call_student_id_student_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."hostel_roll_call"
    ADD CONSTRAINT "hostel_roll_call_student_id_student_id_fk" FOREIGN KEY ("student_id") REFERENCES "public"."student"("id") ON DELETE CASCADE;


--
-- Name: hostel_roll_call hostel_roll_call_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."hostel_roll_call"
    ADD CONSTRAINT "hostel_roll_call_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: hostel_room hostel_room_building_id_hostel_building_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."hostel_room"
    ADD CONSTRAINT "hostel_room_building_id_hostel_building_id_fk" FOREIGN KEY ("building_id") REFERENCES "public"."hostel_building"("id") ON DELETE CASCADE;


--
-- Name: hostel_room hostel_room_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."hostel_room"
    ADD CONSTRAINT "hostel_room_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: integration_audit integration_audit_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."integration_audit"
    ADD CONSTRAINT "integration_audit_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: integration_client integration_client_created_by_id_workspace_member_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."integration_client"
    ADD CONSTRAINT "integration_client_created_by_id_workspace_member_id_fk" FOREIGN KEY ("created_by_id") REFERENCES "public"."workspace_member"("id") ON DELETE SET NULL;


--
-- Name: integration_client integration_client_owner_id_workspace_member_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."integration_client"
    ADD CONSTRAINT "integration_client_owner_id_workspace_member_id_fk" FOREIGN KEY ("owner_id") REFERENCES "public"."workspace_member"("id") ON DELETE SET NULL;


--
-- Name: integration_client integration_client_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."integration_client"
    ADD CONSTRAINT "integration_client_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: integration_delivery integration_delivery_webhook_id_integration_webhook_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."integration_delivery"
    ADD CONSTRAINT "integration_delivery_webhook_id_integration_webhook_id_fk" FOREIGN KEY ("webhook_id") REFERENCES "public"."integration_webhook"("id") ON DELETE CASCADE;


--
-- Name: integration_delivery integration_delivery_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."integration_delivery"
    ADD CONSTRAINT "integration_delivery_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: integration_webhook integration_webhook_created_by_id_workspace_member_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."integration_webhook"
    ADD CONSTRAINT "integration_webhook_created_by_id_workspace_member_id_fk" FOREIGN KEY ("created_by_id") REFERENCES "public"."workspace_member"("id") ON DELETE SET NULL;


--
-- Name: integration_webhook integration_webhook_owner_id_workspace_member_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."integration_webhook"
    ADD CONSTRAINT "integration_webhook_owner_id_workspace_member_id_fk" FOREIGN KEY ("owner_id") REFERENCES "public"."workspace_member"("id") ON DELETE SET NULL;


--
-- Name: integration_webhook integration_webhook_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."integration_webhook"
    ADD CONSTRAINT "integration_webhook_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: leave_entitlement leave_entitlement_staff_id_staff_member_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."leave_entitlement"
    ADD CONSTRAINT "leave_entitlement_staff_id_staff_member_id_fk" FOREIGN KEY ("staff_id") REFERENCES "public"."staff_member"("id") ON DELETE CASCADE;


--
-- Name: leave_entitlement leave_entitlement_type_id_leave_type_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."leave_entitlement"
    ADD CONSTRAINT "leave_entitlement_type_id_leave_type_id_fk" FOREIGN KEY ("type_id") REFERENCES "public"."leave_type"("id") ON DELETE CASCADE;


--
-- Name: leave_entitlement leave_entitlement_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."leave_entitlement"
    ADD CONSTRAINT "leave_entitlement_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: leave_request leave_request_staff_id_staff_member_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."leave_request"
    ADD CONSTRAINT "leave_request_staff_id_staff_member_id_fk" FOREIGN KEY ("staff_id") REFERENCES "public"."staff_member"("id") ON DELETE CASCADE;


--
-- Name: leave_request leave_request_type_id_leave_type_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."leave_request"
    ADD CONSTRAINT "leave_request_type_id_leave_type_id_fk" FOREIGN KEY ("type_id") REFERENCES "public"."leave_type"("id") ON DELETE CASCADE;


--
-- Name: leave_request leave_request_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."leave_request"
    ADD CONSTRAINT "leave_request_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: leave_type leave_type_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."leave_type"
    ADD CONSTRAINT "leave_type_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: library_book library_book_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."library_book"
    ADD CONSTRAINT "library_book_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: library_loan library_loan_book_id_library_book_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."library_loan"
    ADD CONSTRAINT "library_loan_book_id_library_book_id_fk" FOREIGN KEY ("book_id") REFERENCES "public"."library_book"("id") ON DELETE CASCADE;


--
-- Name: library_loan library_loan_fine_charge_id_fee_charge_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."library_loan"
    ADD CONSTRAINT "library_loan_fine_charge_id_fee_charge_id_fk" FOREIGN KEY ("fine_charge_id") REFERENCES "public"."fee_charge"("id") ON DELETE SET NULL;


--
-- Name: library_loan library_loan_staff_id_staff_member_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."library_loan"
    ADD CONSTRAINT "library_loan_staff_id_staff_member_id_fk" FOREIGN KEY ("staff_id") REFERENCES "public"."staff_member"("id") ON DELETE CASCADE;


--
-- Name: library_loan library_loan_student_id_student_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."library_loan"
    ADD CONSTRAINT "library_loan_student_id_student_id_fk" FOREIGN KEY ("student_id") REFERENCES "public"."student"("id") ON DELETE CASCADE;


--
-- Name: library_loan library_loan_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."library_loan"
    ADD CONSTRAINT "library_loan_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: library_rule library_rule_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."library_rule"
    ADD CONSTRAINT "library_rule_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: message_delivery message_delivery_message_id_conversation_message_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."message_delivery"
    ADD CONSTRAINT "message_delivery_message_id_conversation_message_id_fk" FOREIGN KEY ("message_id") REFERENCES "public"."conversation_message"("id") ON DELETE CASCADE;


--
-- Name: notice_class notice_class_class_id_school_class_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."notice_class"
    ADD CONSTRAINT "notice_class_class_id_school_class_id_fk" FOREIGN KEY ("class_id") REFERENCES "public"."school_class"("id") ON DELETE CASCADE;


--
-- Name: notice_class notice_class_notice_id_notice_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."notice_class"
    ADD CONSTRAINT "notice_class_notice_id_notice_id_fk" FOREIGN KEY ("notice_id") REFERENCES "public"."notice"("id") ON DELETE CASCADE;


--
-- Name: notice notice_created_by_id_workspace_member_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."notice"
    ADD CONSTRAINT "notice_created_by_id_workspace_member_id_fk" FOREIGN KEY ("created_by_id") REFERENCES "public"."workspace_member"("id") ON DELETE SET NULL;


--
-- Name: notice_receipt notice_receipt_notice_id_notice_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."notice_receipt"
    ADD CONSTRAINT "notice_receipt_notice_id_notice_id_fk" FOREIGN KEY ("notice_id") REFERENCES "public"."notice"("id") ON DELETE CASCADE;


--
-- Name: notice notice_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."notice"
    ADD CONSTRAINT "notice_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: paper_blueprint paper_blueprint_subject_id_subject_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."paper_blueprint"
    ADD CONSTRAINT "paper_blueprint_subject_id_subject_id_fk" FOREIGN KEY ("subject_id") REFERENCES "public"."subject"("id") ON DELETE CASCADE;


--
-- Name: paper_blueprint paper_blueprint_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."paper_blueprint"
    ADD CONSTRAINT "paper_blueprint_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: paper_draw paper_draw_blueprint_id_paper_blueprint_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."paper_draw"
    ADD CONSTRAINT "paper_draw_blueprint_id_paper_blueprint_id_fk" FOREIGN KEY ("blueprint_id") REFERENCES "public"."paper_blueprint"("id");


--
-- Name: paper_draw paper_draw_exam_paper_id_exam_paper_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."paper_draw"
    ADD CONSTRAINT "paper_draw_exam_paper_id_exam_paper_id_fk" FOREIGN KEY ("exam_paper_id") REFERENCES "public"."exam_paper"("id") ON DELETE SET NULL;


--
-- Name: paper_draw_question paper_draw_question_draw_id_paper_draw_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."paper_draw_question"
    ADD CONSTRAINT "paper_draw_question_draw_id_paper_draw_id_fk" FOREIGN KEY ("draw_id") REFERENCES "public"."paper_draw"("id") ON DELETE CASCADE;


--
-- Name: paper_draw_question paper_draw_question_question_version_id_question_version_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."paper_draw_question"
    ADD CONSTRAINT "paper_draw_question_question_version_id_question_version_id_fk" FOREIGN KEY ("question_version_id") REFERENCES "public"."question_version"("id");


--
-- Name: paper_draw paper_draw_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."paper_draw"
    ADD CONSTRAINT "paper_draw_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: passkey passkey_user_id_user_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."passkey"
    ADD CONSTRAINT "passkey_user_id_user_id_fk" FOREIGN KEY ("user_id") REFERENCES "public"."user"("id") ON DELETE CASCADE;


--
-- Name: pay_run pay_run_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."pay_run"
    ADD CONSTRAINT "pay_run_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: payslip_line payslip_line_claim_id_reimbursement_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."payslip_line"
    ADD CONSTRAINT "payslip_line_claim_id_reimbursement_id_fk" FOREIGN KEY ("claim_id") REFERENCES "public"."reimbursement"("id") ON DELETE SET NULL;


--
-- Name: payslip_line payslip_line_slip_id_payslip_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."payslip_line"
    ADD CONSTRAINT "payslip_line_slip_id_payslip_id_fk" FOREIGN KEY ("slip_id") REFERENCES "public"."payslip"("id") ON DELETE CASCADE;


--
-- Name: payslip_line payslip_line_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."payslip_line"
    ADD CONSTRAINT "payslip_line_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: payslip payslip_run_id_pay_run_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."payslip"
    ADD CONSTRAINT "payslip_run_id_pay_run_id_fk" FOREIGN KEY ("run_id") REFERENCES "public"."pay_run"("id") ON DELETE CASCADE;


--
-- Name: payslip payslip_staff_id_staff_member_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."payslip"
    ADD CONSTRAINT "payslip_staff_id_staff_member_id_fk" FOREIGN KEY ("staff_id") REFERENCES "public"."staff_member"("id") ON DELETE CASCADE;


--
-- Name: payslip payslip_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."payslip"
    ADD CONSTRAINT "payslip_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: period period_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."period"
    ADD CONSTRAINT "period_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: question_event question_event_question_id_question_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."question_event"
    ADD CONSTRAINT "question_event_question_id_question_id_fk" FOREIGN KEY ("question_id") REFERENCES "public"."question"("id") ON DELETE CASCADE;


--
-- Name: question_event question_event_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."question_event"
    ADD CONSTRAINT "question_event_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: question question_subject_id_subject_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."question"
    ADD CONSTRAINT "question_subject_id_subject_id_fk" FOREIGN KEY ("subject_id") REFERENCES "public"."subject"("id") ON DELETE CASCADE;


--
-- Name: question_version question_version_question_id_question_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."question_version"
    ADD CONSTRAINT "question_version_question_id_question_id_fk" FOREIGN KEY ("question_id") REFERENCES "public"."question"("id") ON DELETE CASCADE;


--
-- Name: question_version question_version_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."question_version"
    ADD CONSTRAINT "question_version_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: question question_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."question"
    ADD CONSTRAINT "question_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: record_activity record_activity_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."record_activity"
    ADD CONSTRAINT "record_activity_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: record_file record_file_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."record_file"
    ADD CONSTRAINT "record_file_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: record_meeting record_meeting_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."record_meeting"
    ADD CONSTRAINT "record_meeting_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: record_note record_note_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."record_note"
    ADD CONSTRAINT "record_note_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: record_task record_task_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."record_task"
    ADD CONSTRAINT "record_task_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: reimbursement reimbursement_paid_through_run_id_pay_run_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."reimbursement"
    ADD CONSTRAINT "reimbursement_paid_through_run_id_pay_run_id_fk" FOREIGN KEY ("paid_through_run_id") REFERENCES "public"."pay_run"("id") ON DELETE SET NULL;


--
-- Name: reimbursement reimbursement_staff_id_staff_member_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."reimbursement"
    ADD CONSTRAINT "reimbursement_staff_id_staff_member_id_fk" FOREIGN KEY ("staff_id") REFERENCES "public"."staff_member"("id") ON DELETE CASCADE;


--
-- Name: reimbursement reimbursement_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."reimbursement"
    ADD CONSTRAINT "reimbursement_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: report_release report_release_academic_year_id_academic_year_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."report_release"
    ADD CONSTRAINT "report_release_academic_year_id_academic_year_id_fk" FOREIGN KEY ("academic_year_id") REFERENCES "public"."academic_year"("id");


--
-- Name: report_release report_release_class_id_school_class_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."report_release"
    ADD CONSTRAINT "report_release_class_id_school_class_id_fk" FOREIGN KEY ("class_id") REFERENCES "public"."school_class"("id") ON DELETE CASCADE;


--
-- Name: report_release report_release_period_id_academic_period_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."report_release"
    ADD CONSTRAINT "report_release_period_id_academic_period_id_fk" FOREIGN KEY ("period_id") REFERENCES "public"."academic_period"("id") ON DELETE CASCADE;


--
-- Name: report_release report_release_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."report_release"
    ADD CONSTRAINT "report_release_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: report_remark report_remark_academic_year_id_academic_year_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."report_remark"
    ADD CONSTRAINT "report_remark_academic_year_id_academic_year_id_fk" FOREIGN KEY ("academic_year_id") REFERENCES "public"."academic_year"("id");


--
-- Name: report_remark report_remark_period_id_academic_period_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."report_remark"
    ADD CONSTRAINT "report_remark_period_id_academic_period_id_fk" FOREIGN KEY ("period_id") REFERENCES "public"."academic_period"("id") ON DELETE CASCADE;


--
-- Name: report_remark report_remark_student_id_student_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."report_remark"
    ADD CONSTRAINT "report_remark_student_id_student_id_fk" FOREIGN KEY ("student_id") REFERENCES "public"."student"("id") ON DELETE CASCADE;


--
-- Name: report_remark report_remark_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."report_remark"
    ADD CONSTRAINT "report_remark_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: salary_component salary_component_structure_id_salary_structure_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."salary_component"
    ADD CONSTRAINT "salary_component_structure_id_salary_structure_id_fk" FOREIGN KEY ("structure_id") REFERENCES "public"."salary_structure"("id") ON DELETE CASCADE;


--
-- Name: salary_component salary_component_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."salary_component"
    ADD CONSTRAINT "salary_component_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: salary_structure salary_structure_staff_id_staff_member_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."salary_structure"
    ADD CONSTRAINT "salary_structure_staff_id_staff_member_id_fk" FOREIGN KEY ("staff_id") REFERENCES "public"."staff_member"("id") ON DELETE CASCADE;


--
-- Name: salary_structure salary_structure_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."salary_structure"
    ADD CONSTRAINT "salary_structure_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: scholarship_adjustment scholarship_adjustment_award_id_scholarship_award_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."scholarship_adjustment"
    ADD CONSTRAINT "scholarship_adjustment_award_id_scholarship_award_id_fk" FOREIGN KEY ("award_id") REFERENCES "public"."scholarship_award"("id") ON DELETE CASCADE;


--
-- Name: scholarship_adjustment scholarship_adjustment_charge_id_fee_charge_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."scholarship_adjustment"
    ADD CONSTRAINT "scholarship_adjustment_charge_id_fee_charge_id_fk" FOREIGN KEY ("charge_id") REFERENCES "public"."fee_charge"("id") ON DELETE SET NULL;


--
-- Name: scholarship_adjustment scholarship_adjustment_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."scholarship_adjustment"
    ADD CONSTRAINT "scholarship_adjustment_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: scholarship_award scholarship_award_decided_by_id_workspace_member_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."scholarship_award"
    ADD CONSTRAINT "scholarship_award_decided_by_id_workspace_member_id_fk" FOREIGN KEY ("decided_by_id") REFERENCES "public"."workspace_member"("id") ON DELETE SET NULL;


--
-- Name: scholarship_award scholarship_award_raised_by_id_workspace_member_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."scholarship_award"
    ADD CONSTRAINT "scholarship_award_raised_by_id_workspace_member_id_fk" FOREIGN KEY ("raised_by_id") REFERENCES "public"."workspace_member"("id") ON DELETE SET NULL;


--
-- Name: scholarship_award scholarship_award_revoked_by_id_workspace_member_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."scholarship_award"
    ADD CONSTRAINT "scholarship_award_revoked_by_id_workspace_member_id_fk" FOREIGN KEY ("revoked_by_id") REFERENCES "public"."workspace_member"("id") ON DELETE SET NULL;


--
-- Name: scholarship_award scholarship_award_scheme_id_scholarship_scheme_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."scholarship_award"
    ADD CONSTRAINT "scholarship_award_scheme_id_scholarship_scheme_id_fk" FOREIGN KEY ("scheme_id") REFERENCES "public"."scholarship_scheme"("id");


--
-- Name: scholarship_award scholarship_award_student_id_student_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."scholarship_award"
    ADD CONSTRAINT "scholarship_award_student_id_student_id_fk" FOREIGN KEY ("student_id") REFERENCES "public"."student"("id") ON DELETE CASCADE;


--
-- Name: scholarship_award scholarship_award_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."scholarship_award"
    ADD CONSTRAINT "scholarship_award_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: scholarship_scheme scholarship_scheme_created_by_id_workspace_member_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."scholarship_scheme"
    ADD CONSTRAINT "scholarship_scheme_created_by_id_workspace_member_id_fk" FOREIGN KEY ("created_by_id") REFERENCES "public"."workspace_member"("id") ON DELETE SET NULL;


--
-- Name: scholarship_scheme scholarship_scheme_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."scholarship_scheme"
    ADD CONSTRAINT "scholarship_scheme_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: school_class school_class_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."school_class"
    ADD CONSTRAINT "school_class_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: security_event security_event_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."security_event"
    ADD CONSTRAINT "security_event_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: service_request service_request_assignee_id_workspace_member_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."service_request"
    ADD CONSTRAINT "service_request_assignee_id_workspace_member_id_fk" FOREIGN KEY ("assignee_id") REFERENCES "public"."workspace_member"("id") ON DELETE SET NULL;


--
-- Name: service_request_counter service_request_counter_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."service_request_counter"
    ADD CONSTRAINT "service_request_counter_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: service_request service_request_raised_by_member_id_workspace_member_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."service_request"
    ADD CONSTRAINT "service_request_raised_by_member_id_workspace_member_id_fk" FOREIGN KEY ("raised_by_member_id") REFERENCES "public"."workspace_member"("id") ON DELETE SET NULL;


--
-- Name: service_request service_request_student_id_student_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."service_request"
    ADD CONSTRAINT "service_request_student_id_student_id_fk" FOREIGN KEY ("student_id") REFERENCES "public"."student"("id") ON DELETE SET NULL;


--
-- Name: service_request_update service_request_update_request_id_service_request_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."service_request_update"
    ADD CONSTRAINT "service_request_update_request_id_service_request_id_fk" FOREIGN KEY ("request_id") REFERENCES "public"."service_request"("id") ON DELETE CASCADE;


--
-- Name: service_request_update service_request_update_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."service_request_update"
    ADD CONSTRAINT "service_request_update_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: service_request service_request_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."service_request"
    ADD CONSTRAINT "service_request_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: session session_user_id_user_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."session"
    ADD CONSTRAINT "session_user_id_user_id_fk" FOREIGN KEY ("user_id") REFERENCES "public"."user"("id") ON DELETE CASCADE;


--
-- Name: sso_provider sso_provider_user_id_user_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."sso_provider"
    ADD CONSTRAINT "sso_provider_user_id_user_id_fk" FOREIGN KEY ("user_id") REFERENCES "public"."user"("id") ON DELETE CASCADE;


--
-- Name: staff_day staff_day_staff_id_staff_member_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."staff_day"
    ADD CONSTRAINT "staff_day_staff_id_staff_member_id_fk" FOREIGN KEY ("staff_id") REFERENCES "public"."staff_member"("id") ON DELETE CASCADE;


--
-- Name: staff_day staff_day_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."staff_day"
    ADD CONSTRAINT "staff_day_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: staff_member staff_member_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."staff_member"
    ADD CONSTRAINT "staff_member_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: staff_shift staff_shift_staff_id_staff_member_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."staff_shift"
    ADD CONSTRAINT "staff_shift_staff_id_staff_member_id_fk" FOREIGN KEY ("staff_id") REFERENCES "public"."staff_member"("id") ON DELETE CASCADE;


--
-- Name: staff_shift staff_shift_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."staff_shift"
    ADD CONSTRAINT "staff_shift_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: student student_class_id_school_class_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."student"
    ADD CONSTRAINT "student_class_id_school_class_id_fk" FOREIGN KEY ("class_id") REFERENCES "public"."school_class"("id") ON DELETE SET NULL;


--
-- Name: student student_section_id_class_section_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."student"
    ADD CONSTRAINT "student_section_id_class_section_id_fk" FOREIGN KEY ("section_id") REFERENCES "public"."class_section"("id") ON DELETE SET NULL;


--
-- Name: student student_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."student"
    ADD CONSTRAINT "student_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: student_year student_year_academic_year_id_academic_year_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."student_year"
    ADD CONSTRAINT "student_year_academic_year_id_academic_year_id_fk" FOREIGN KEY ("academic_year_id") REFERENCES "public"."academic_year"("id");


--
-- Name: student_year student_year_class_id_school_class_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."student_year"
    ADD CONSTRAINT "student_year_class_id_school_class_id_fk" FOREIGN KEY ("class_id") REFERENCES "public"."school_class"("id") ON DELETE SET NULL;


--
-- Name: student_year student_year_section_id_class_section_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."student_year"
    ADD CONSTRAINT "student_year_section_id_class_section_id_fk" FOREIGN KEY ("section_id") REFERENCES "public"."class_section"("id") ON DELETE SET NULL;


--
-- Name: student_year student_year_student_id_student_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."student_year"
    ADD CONSTRAINT "student_year_student_id_student_id_fk" FOREIGN KEY ("student_id") REFERENCES "public"."student"("id") ON DELETE CASCADE;


--
-- Name: student_year student_year_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."student_year"
    ADD CONSTRAINT "student_year_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: subject subject_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."subject"
    ADD CONSTRAINT "subject_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: syllabus syllabus_academic_year_id_academic_year_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."syllabus"
    ADD CONSTRAINT "syllabus_academic_year_id_academic_year_id_fk" FOREIGN KEY ("academic_year_id") REFERENCES "public"."academic_year"("id") ON DELETE CASCADE;


--
-- Name: syllabus syllabus_class_id_school_class_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."syllabus"
    ADD CONSTRAINT "syllabus_class_id_school_class_id_fk" FOREIGN KEY ("class_id") REFERENCES "public"."school_class"("id") ON DELETE CASCADE;


--
-- Name: syllabus_coverage syllabus_coverage_section_id_class_section_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."syllabus_coverage"
    ADD CONSTRAINT "syllabus_coverage_section_id_class_section_id_fk" FOREIGN KEY ("section_id") REFERENCES "public"."class_section"("id") ON DELETE CASCADE;


--
-- Name: syllabus_coverage syllabus_coverage_syllabus_id_syllabus_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."syllabus_coverage"
    ADD CONSTRAINT "syllabus_coverage_syllabus_id_syllabus_id_fk" FOREIGN KEY ("syllabus_id") REFERENCES "public"."syllabus"("id") ON DELETE CASCADE;


--
-- Name: syllabus_coverage syllabus_coverage_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."syllabus_coverage"
    ADD CONSTRAINT "syllabus_coverage_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: syllabus syllabus_subject_id_subject_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."syllabus"
    ADD CONSTRAINT "syllabus_subject_id_subject_id_fk" FOREIGN KEY ("subject_id") REFERENCES "public"."subject"("id") ON DELETE CASCADE;


--
-- Name: syllabus_topic syllabus_topic_version_id_syllabus_version_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."syllabus_topic"
    ADD CONSTRAINT "syllabus_topic_version_id_syllabus_version_id_fk" FOREIGN KEY ("version_id") REFERENCES "public"."syllabus_version"("id") ON DELETE CASCADE;


--
-- Name: syllabus_topic syllabus_topic_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."syllabus_topic"
    ADD CONSTRAINT "syllabus_topic_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: syllabus_version syllabus_version_syllabus_id_syllabus_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."syllabus_version"
    ADD CONSTRAINT "syllabus_version_syllabus_id_syllabus_id_fk" FOREIGN KEY ("syllabus_id") REFERENCES "public"."syllabus"("id") ON DELETE CASCADE;


--
-- Name: syllabus_version syllabus_version_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."syllabus_version"
    ADD CONSTRAINT "syllabus_version_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: syllabus syllabus_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."syllabus"
    ADD CONSTRAINT "syllabus_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: timetable_cover timetable_cover_absent_teacher_id_workspace_member_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."timetable_cover"
    ADD CONSTRAINT "timetable_cover_absent_teacher_id_workspace_member_id_fk" FOREIGN KEY ("absent_teacher_id") REFERENCES "public"."workspace_member"("id") ON DELETE SET NULL;


--
-- Name: timetable_cover timetable_cover_class_id_school_class_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."timetable_cover"
    ADD CONSTRAINT "timetable_cover_class_id_school_class_id_fk" FOREIGN KEY ("class_id") REFERENCES "public"."school_class"("id") ON DELETE CASCADE;


--
-- Name: timetable_cover timetable_cover_period_id_period_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."timetable_cover"
    ADD CONSTRAINT "timetable_cover_period_id_period_id_fk" FOREIGN KEY ("period_id") REFERENCES "public"."period"("id") ON DELETE CASCADE;


--
-- Name: timetable_cover timetable_cover_section_id_class_section_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."timetable_cover"
    ADD CONSTRAINT "timetable_cover_section_id_class_section_id_fk" FOREIGN KEY ("section_id") REFERENCES "public"."class_section"("id") ON DELETE CASCADE;


--
-- Name: timetable_cover timetable_cover_substitute_id_workspace_member_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."timetable_cover"
    ADD CONSTRAINT "timetable_cover_substitute_id_workspace_member_id_fk" FOREIGN KEY ("substitute_id") REFERENCES "public"."workspace_member"("id") ON DELETE CASCADE;


--
-- Name: timetable_cover timetable_cover_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."timetable_cover"
    ADD CONSTRAINT "timetable_cover_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: timetable_entry timetable_entry_class_id_school_class_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."timetable_entry"
    ADD CONSTRAINT "timetable_entry_class_id_school_class_id_fk" FOREIGN KEY ("class_id") REFERENCES "public"."school_class"("id") ON DELETE CASCADE;


--
-- Name: timetable_entry timetable_entry_period_id_period_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."timetable_entry"
    ADD CONSTRAINT "timetable_entry_period_id_period_id_fk" FOREIGN KEY ("period_id") REFERENCES "public"."period"("id") ON DELETE CASCADE;


--
-- Name: timetable_entry timetable_entry_section_id_class_section_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."timetable_entry"
    ADD CONSTRAINT "timetable_entry_section_id_class_section_id_fk" FOREIGN KEY ("section_id") REFERENCES "public"."class_section"("id") ON DELETE CASCADE;


--
-- Name: timetable_entry timetable_entry_subject_id_subject_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."timetable_entry"
    ADD CONSTRAINT "timetable_entry_subject_id_subject_id_fk" FOREIGN KEY ("subject_id") REFERENCES "public"."subject"("id") ON DELETE CASCADE;


--
-- Name: timetable_entry timetable_entry_teacher_id_workspace_member_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."timetable_entry"
    ADD CONSTRAINT "timetable_entry_teacher_id_workspace_member_id_fk" FOREIGN KEY ("teacher_id") REFERENCES "public"."workspace_member"("id") ON DELETE SET NULL;


--
-- Name: timetable_entry timetable_entry_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."timetable_entry"
    ADD CONSTRAINT "timetable_entry_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: transport_allocation transport_allocation_route_id_transport_route_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."transport_allocation"
    ADD CONSTRAINT "transport_allocation_route_id_transport_route_id_fk" FOREIGN KEY ("route_id") REFERENCES "public"."transport_route"("id") ON DELETE CASCADE;


--
-- Name: transport_allocation transport_allocation_stop_id_transport_stop_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."transport_allocation"
    ADD CONSTRAINT "transport_allocation_stop_id_transport_stop_id_fk" FOREIGN KEY ("stop_id") REFERENCES "public"."transport_stop"("id") ON DELETE SET NULL;


--
-- Name: transport_allocation transport_allocation_student_id_student_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."transport_allocation"
    ADD CONSTRAINT "transport_allocation_student_id_student_id_fk" FOREIGN KEY ("student_id") REFERENCES "public"."student"("id") ON DELETE CASCADE;


--
-- Name: transport_allocation transport_allocation_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."transport_allocation"
    ADD CONSTRAINT "transport_allocation_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: transport_boarding transport_boarding_route_id_transport_route_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."transport_boarding"
    ADD CONSTRAINT "transport_boarding_route_id_transport_route_id_fk" FOREIGN KEY ("route_id") REFERENCES "public"."transport_route"("id") ON DELETE CASCADE;


--
-- Name: transport_boarding transport_boarding_student_id_student_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."transport_boarding"
    ADD CONSTRAINT "transport_boarding_student_id_student_id_fk" FOREIGN KEY ("student_id") REFERENCES "public"."student"("id") ON DELETE CASCADE;


--
-- Name: transport_boarding transport_boarding_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."transport_boarding"
    ADD CONSTRAINT "transport_boarding_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: transport_route transport_route_vehicle_id_transport_vehicle_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."transport_route"
    ADD CONSTRAINT "transport_route_vehicle_id_transport_vehicle_id_fk" FOREIGN KEY ("vehicle_id") REFERENCES "public"."transport_vehicle"("id") ON DELETE SET NULL;


--
-- Name: transport_route transport_route_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."transport_route"
    ADD CONSTRAINT "transport_route_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: transport_stop transport_stop_route_id_transport_route_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."transport_stop"
    ADD CONSTRAINT "transport_stop_route_id_transport_route_id_fk" FOREIGN KEY ("route_id") REFERENCES "public"."transport_route"("id") ON DELETE CASCADE;


--
-- Name: transport_stop transport_stop_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."transport_stop"
    ADD CONSTRAINT "transport_stop_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: transport_vehicle transport_vehicle_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."transport_vehicle"
    ADD CONSTRAINT "transport_vehicle_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: two_factor two_factor_user_id_user_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."two_factor"
    ADD CONSTRAINT "two_factor_user_id_user_id_fk" FOREIGN KEY ("user_id") REFERENCES "public"."user"("id") ON DELETE CASCADE;


--
-- Name: workflow_case workflow_case_flow_id_workflow_flow_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."workflow_case"
    ADD CONSTRAINT "workflow_case_flow_id_workflow_flow_id_fk" FOREIGN KEY ("flow_id") REFERENCES "public"."workflow_flow"("id") ON DELETE SET NULL;


--
-- Name: workflow_case workflow_case_requested_by_id_workspace_member_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."workflow_case"
    ADD CONSTRAINT "workflow_case_requested_by_id_workspace_member_id_fk" FOREIGN KEY ("requested_by_id") REFERENCES "public"."workspace_member"("id") ON DELETE SET NULL;


--
-- Name: workflow_case workflow_case_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."workflow_case"
    ADD CONSTRAINT "workflow_case_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: workflow_event workflow_event_case_id_workflow_case_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."workflow_event"
    ADD CONSTRAINT "workflow_event_case_id_workflow_case_id_fk" FOREIGN KEY ("case_id") REFERENCES "public"."workflow_case"("id") ON DELETE CASCADE;


--
-- Name: workflow_flow workflow_flow_created_by_id_workspace_member_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."workflow_flow"
    ADD CONSTRAINT "workflow_flow_created_by_id_workspace_member_id_fk" FOREIGN KEY ("created_by_id") REFERENCES "public"."workspace_member"("id") ON DELETE SET NULL;


--
-- Name: workflow_flow workflow_flow_escalate_member_id_workspace_member_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."workflow_flow"
    ADD CONSTRAINT "workflow_flow_escalate_member_id_workspace_member_id_fk" FOREIGN KEY ("escalate_member_id") REFERENCES "public"."workspace_member"("id") ON DELETE SET NULL;


--
-- Name: workflow_flow workflow_flow_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."workflow_flow"
    ADD CONSTRAINT "workflow_flow_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: workspace_invitation workspace_invitation_invited_by_user_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."workspace_invitation"
    ADD CONSTRAINT "workspace_invitation_invited_by_user_id_fk" FOREIGN KEY ("invited_by") REFERENCES "public"."user"("id") ON DELETE SET NULL;


--
-- Name: workspace_invitation workspace_invitation_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."workspace_invitation"
    ADD CONSTRAINT "workspace_invitation_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: workspace_member workspace_member_user_id_user_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."workspace_member"
    ADD CONSTRAINT "workspace_member_user_id_user_id_fk" FOREIGN KEY ("user_id") REFERENCES "public"."user"("id") ON DELETE CASCADE;


--
-- Name: workspace_member workspace_member_workspace_id_workspace_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."workspace_member"
    ADD CONSTRAINT "workspace_member_workspace_id_workspace_id_fk" FOREIGN KEY ("workspace_id") REFERENCES "public"."workspace"("id") ON DELETE CASCADE;


--
-- Name: workspace workspace_user_id_user_id_fk; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY "public"."workspace"
    ADD CONSTRAINT "workspace_user_id_user_id_fk" FOREIGN KEY ("user_id") REFERENCES "public"."user"("id") ON DELETE CASCADE;


--
-- PostgreSQL database dump complete
--
