// Run with parity/legacy as the working directory (`cd parity/legacy && tsx ../gen/data-records.ts`):
// the legacy modules it loads are decorated.
//
// What a download of an institution's records is made of, run through the real legacy functions:
// the text both sides fingerprint and its SHA-256, a row of a download as its import reads it, the
// sentence for a list that is too long, and each list's headings and import fields in an
// institution's own words.
import { SYNTHETIC_ENV } from "../legacy/test/support/synthetic-env.ts";
import { writeFixture, writeFixtureAsync } from "../lib/emit.ts";
import type { Rng } from "../lib/prng.ts";

Object.assign(process.env, SYNTHETIC_ENV);
const { canonicalExport, EXPORT_DATASETS } =
  await import("../../../web/src/lib/domain/data-records/data-records.ts");
const { sha256Hex } = await import("../legacy/src/shared/utils/hash.ts");
const { wholeUnits } = await import("../../../web/src/lib/domain/money/money.ts");
const { termsOfWorkspace } = await import("../../../../apps/web/src/lib/institution/terms.ts");
const { importRowOf } = await import("../legacy/src/data-records/restore-checks.service.ts");
const { DATASETS } = await import("../legacy/src/data-records/datasets.ts");
const { readSnapshot } = await import("../legacy/src/data-records/snapshot.ts");

const CURRENCIES = ["INR", "USD", "JPY", "KWD", "BHD", "CLP", "EUR", "XXX"];
const WORDS = [
  "Asha",
  "Rao",
  "",
  " ",
  "  padded  ",
  'say "hi"',
  "back\\slash",
  "line\nbreak",
  "tab\there",
  "\u0000\u001f",
  "\u2028\u2029",
  "ü日本😀",
  "=HYPERLINK(1)",
  "007",
  "</script>",
  "{x}",
];

function cell(r: Rng): string | number | null {
  const roll = r.next();
  if (roll < 0.4) return r.pick(WORDS);
  if (roll < 0.55) return null;
  if (roll < 0.7) return r.int(0, 100_000);
  const minor = r.pick([0, 1, 5, 99, 100, 150_050, 150_000, r.int(0, 10 ** 12), r.int(0, 2 ** 40)]);
  return wholeUnits(minor, r.pick(CURRENCIES));
}

writeFixture(
  "data_records_canonical",
  "packages/shared/src/data-records/data-records.ts",
  (r) => {
    const width = r.int(0, 5);
    return {
      columns: Array.from({ length: width }, () => r.pick(WORDS)),
      rows: Array.from({ length: r.int(0, 4) }, () => Array.from({ length: width }, () => cell(r))),
    };
  },
  (i) => {
    const text = canonicalExport(i.columns, i.rows);
    return { text, checksum: sha256Hex(text) };
  },
  400,
);

const KEYS = ["name", "amount", "dueDate", "line", "admissionNumber", "x"];
writeFixture(
  "data_records_import_row",
  "legacy/src/data-records/restore-checks.service.ts",
  (r) => {
    const keys = Array.from({ length: r.int(0, 6) }, () => (r.chance(0.3) ? null : r.pick(KEYS)));
    const cells = Array.from({ length: r.int(0, 6) }, () => cell(r));
    return { keys, cells, line: r.int(2, 5000) };
  },
  (i) => ({ row: importRowOf(i.keys, i.cells, i.line) }),
  400,
);

await writeFixtureAsync(
  "data_records_too_long",
  "legacy/src/data-records/snapshot.ts",
  (r) => ({
    total: r.pick([
      50_001,
      50_002,
      99_999,
      100_000,
      123_456,
      1_000_000,
      1_234_567_890,
      r.int(50_001, 10 ** 9),
    ]),
  }),
  async (i) => {
    // A list that reports `total` rows, read through the real `readSnapshot`.
    const source = {
      select: () => ({ from: () => ({ where: async () => [{ total: i.total }] }) }),
    };
    try {
      await readSnapshot(source as never, "students", {
        workspaceId: "w",
        currency: "USD",
        terms: termsOfWorkspace({}),
      });
      return { err: "read" };
    } catch (error) {
      return { err: (error as Error).message };
    }
  },
  40,
);

const TYPES = ["school", "college", "university", "training", "other", "bogus", ""];
const KINDS = [
  "k12",
  "primary",
  "preschool",
  "special",
  "degree-college",
  "junior-college",
  "university",
  "polytechnic",
  "coaching",
  "skills",
  "other",
  "",
  "nope",
];
const COUNTRIES = [
  "IN",
  "US",
  "GB",
  "CA",
  "AU",
  "NG",
  "KE",
  "AE",
  "SA",
  "PH",
  "DE",
  "JP",
  "ZA",
  "",
  "XX",
];
const TERMS = ["annual", "term", "semester", "trimester", "quarter", "module", "", "bogus"];

writeFixture(
  "data_records_dataset",
  "legacy/src/data-records/datasets/*.ts",
  (r) => ({
    dataset: r.pick(EXPORT_DATASETS),
    type: r.pick(TYPES),
    institutionKind: r.pick(KINDS),
    countryCode: r.pick(COUNTRIES),
    registration: r.chance(0.2)
      ? r.pick([null, 5, [], "x"])
      : { termSystem: r.pick(TERMS), levels: r.pick([["primary"], [], ["bachelor", 5]]) },
    currency: r.pick(CURRENCIES),
  }),
  (i) => {
    const terms = termsOfWorkspace({
      type: i.type,
      institutionKind: i.institutionKind,
      countryCode: i.countryCode,
      registration: i.registration,
    });
    const dataset = DATASETS[i.dataset as keyof typeof DATASETS];
    return {
      columns: dataset.columns({ workspaceId: "w", currency: i.currency, terms }),
      importKeys: dataset.importKeys,
      permission: dataset.permission,
    };
  },
  600,
);
