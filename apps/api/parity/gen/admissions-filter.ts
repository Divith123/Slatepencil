// What the applicant lists ask the database, rendered by Drizzle from the REAL legacy conditions
// (`applicant-search.ts`, `leads-query.ts`, `applicant-sort.ts`): the SQL text and the values bound.
// The Rust builders in `services/api/src/admissions/lists/filter.rs` must write the same text and bind
// the same values. Column quoting and runs of space are normalised; nothing else is.
import { SYNTHETIC_ENV } from "../legacy/test/support/synthetic-env.ts";
import { writeFixture } from "../lib/emit.ts";
import type { Rng } from "../lib/prng.ts";

Object.assign(process.env, SYNTHETIC_ENV);
// drizzle-orm lives in parity/legacy/node_modules, so it is imported from there.
const orm = "../legacy/node_modules/drizzle-orm";
const { PgDialect } = await import(`${orm}/pg-core/index.js`);
const { and, eq, sql } = await import(`${orm}/index.js`);
const { applicantFilter } = await import("../legacy/src/admissions/applicant-search.ts");
const { leadFilter, matchFilter } = await import("../legacy/src/admissions/leads-query.ts");
const { applicantOrder, readApplicantSort } =
  await import("../legacy/src/admissions/applicant-sort.ts");
const { applicant } = await import("../legacy/src/database/schema/index.ts");

const dialect = new PgDialect();
const flat = (text: string) => text.replaceAll('"', "").replace(/\s+/g, " ").trim();
const render = (query: unknown) => {
  if (query === undefined) return { sql: "", params: [] as unknown[] };
  const built = dialect.sqlToQuery(query as never);
  return { sql: flat(built.sql), params: built.params };
};

const UUID = "3f2c1a9e-0000-4000-8000-000000000001";
const typed = (r: Rng): string =>
  r.pick([
    "",
    " ",
    "asha",
    "  Asha Rao ",
    "98765",
    "+91 98765-43210",
    "12",
    "100%_off",
    "a\\b",
    "x".repeat(81),
    "😀".repeat(41),
    "a\u00a0b",
    "Iyer",
    "98765 43210 98",
    "٣٣٣",
  ]);
const stages = (r: Rng): string =>
  r.pick([
    "",
    "applied",
    "offered,accepted",
    " enquiry , declined ",
    "nonsense",
    "applied,nonsense,withdrawn",
    "ENQUIRY",
    "enrolled,enrolled",
  ]);
const sources = (r: Rng): string =>
  r.pick(["", "phone", "walk-in, website", "nonsense", "campaign,other,referral", "PHONE"]);
const owners = (r: Rng): string =>
  r.pick([
    "",
    "mine",
    " mine ",
    "unassigned",
    UUID,
    UUID.toUpperCase(),
    "nobody",
    `${UUID} `,
    "MINE",
  ]);
const sorts = (r: Rng): string =>
  r.pick([
    "",
    "name",
    "-name",
    "stage",
    "-stage",
    "class",
    "-class",
    "source",
    "enquired",
    "-enquired",
    "applied",
    "-applied",
    "phone",
    "-phone",
    "recent",
    "-recent",
    "nonsense",
    "-",
    "--name",
  ]);
const phones = (r: Rng): string =>
  r.pick([
    "",
    "98765",
    "9876543210",
    "+91 98765 43210",
    "(044) 2345 6789",
    "abc",
    "1234567",
    "123456",
  ]);
const emails = (r: Rng): string => r.pick(["", " ", "Meera@Example.test", "  a@b.co ", "A@B.CO"]);

type Input = Record<string, unknown>;
const maybe = (r: Rng, p: number, make: (r: Rng) => string): string | undefined =>
  r.chance(p) ? make(r) : undefined;

writeFixture(
  "admissions_filter",
  "legacy/src/admissions/{applicant-search,leads-query,applicant-sort}.ts",
  (r) => {
    const kind = r.pick(["applicants", "leads", "matches"]);
    const input: Input = { kind, workspace: r.pick(["w1", "w-aaaaaaaa"]) };
    if (kind === "matches") {
      const phone = maybe(r, 0.7, phones);
      const email = maybe(r, 0.6, emails);
      if (phone !== undefined) input.phone = phone;
      if (email !== undefined) input.email = email;
      return input;
    }
    for (const [key, make] of [
      ["q", typed],
      ["stage", stages],
      ["classId", (x: Rng) => x.pick(["", " ", UUID, " c1 ", "c2"])],
      ["sort", sorts],
    ] as const) {
      const value = maybe(r, 0.5, make);
      if (value !== undefined) input[key] = value;
    }
    if (kind === "leads") {
      for (const [key, make] of [
        ["source", sources],
        ["owner", owners],
      ] as const) {
        const value = maybe(r, 0.5, make);
        if (value !== undefined) input[key] = value;
      }
      const overdue = maybe(r, 0.4, (x) => x.pick(["true", "false"]));
      if (overdue !== undefined) input.overdue = overdue;
      input.viewer = r.pick(["m1", UUID]);
      input.today = r.pick(["2026-11-06", "2020-01-01"]);
    }
    return input;
  },
  (input: Input) => {
    const w = input.workspace as string;
    const str = (key: string) => input[key] as string | undefined;
    if (input.kind === "matches") {
      const found = matchFilter(str("phone"), str("email"));
      if (found === undefined) return { none: true };
      return { where: render(and(eq(applicant.workspaceId, w), found)) };
    }
    const query = {
      q: str("q"),
      stage: str("stage"),
      classId: str("classId"),
      source: str("source"),
      owner: str("owner"),
      overdue: str("overdue"),
    };
    const where =
      input.kind === "leads"
        ? leadFilter(w, query, input.viewer as string, input.today as string)
        : applicantFilter(w, query);
    const sort = readApplicantSort(
      input.kind === "leads" ? (str("sort") ?? "-enquired") : str("sort"),
    );
    const order = sql.join([...applicantOrder(sort), sql`${applicant.id} asc`], sql`, `);
    return { where: render(where), order: render(order).sql };
  },
  1000,
);
