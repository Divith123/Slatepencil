import { SYNTHETIC_ENV } from "../legacy/test/support/synthetic-env.ts";
import { writeFixture } from "../lib/emit.ts";
import type { Rng } from "../lib/prng.ts";

// classes.service.ts reads its settings when it is imported, so give it the synthetic environment the
// legacy unit tests use. Nothing connects to a database.
Object.assign(process.env, SYNTHETIC_ENV);
const { readCapacity } = await import("../legacy/src/classes/classes.service.ts");
const { parseStage } = await import("../legacy/src/classes/stages.ts");
const { matchClass, nameForNewClass } = await import("../legacy/src/classes/class-matching.ts");

const LEGACY = "legacy/src/classes/*.ts";

const capacities: unknown[] = [
  null,
  "",
  " ",
  "12",
  " 7 ",
  "1e2",
  "0x10",
  "0b11",
  "5000",
  "5001",
  "0",
  "-1",
  "1.5",
  "abc",
  "1_0",
  0,
  1,
  40,
  5000,
  5001,
  -3,
  2.5,
  1e2,
  true,
  false,
  {},
  [],
  "٣",
];
writeFixture(
  "classes_read_capacity",
  LEGACY,
  (r) => ({ value: r.chance(0.6) ? r.pick(capacities) : r.int(-5, 5200) }),
  (i) => {
    try {
      return { ok: readCapacity(i.value) };
    } catch {
      return { error: true };
    }
  },
);

const stages: unknown[] = [
  "pre-primary",
  "primary",
  "middle",
  "secondary",
  "senior-secondary",
  "Primary",
  " primary",
  "college",
  "",
  null,
  5,
  true,
  {},
  [],
];
writeFixture(
  "classes_parse_stage",
  LEGACY,
  (r) => ({ value: r.pick(stages) }),
  (i) => {
    const stage = parseStage(i.value);
    return stage === undefined ? { invalid: true } : { stage };
  },
);

const CLASS_NAMES = [
  "Class 1",
  "Class 2",
  "Class 10",
  "Class 5",
  "class 5",
  "Grade 5",
  "Grade 6",
  "Nursery",
  "LKG",
  "UKG",
  "5",
  "Std 7",
  "Year 9",
  "Form 4A",
  "Class 5 ",
  " Class 6",
  "Class  7",
  "Grade-8",
  "9",
  "Class 05",
];
const typed = [
  "5",
  "05",
  "6",
  "10",
  "1",
  "class 5",
  "CLASS 5",
  "Class 5",
  "grade 6",
  "  7  ",
  "9",
  "12",
  "Nursery",
  "V",
  "",
  " ",
  "0",
  "00",
  "000",
  "12345678901234567890",
  "5a",
  "-5",
  "٥",
];
const some = (r: Rng) => Array.from({ length: r.int(0, 7) }, () => r.pick(CLASS_NAMES));
writeFixture(
  "classes_match",
  LEGACY,
  (r) => ({ input: r.pick(typed), classes: some(r).map((name, i) => ({ id: `c${i}`, name })) }),
  (i) => {
    const result = matchClass(i.input, i.classes);
    return result.match ? { id: result.match.id } : { none: true, ambiguous: result.ambiguous };
  },
);
writeFixture(
  "classes_new_name",
  LEGACY,
  (r) => ({ input: r.pick(typed), classes: some(r).map((name, i) => ({ id: `c${i}`, name })) }),
  (i) => nameForNewClass(i.input, i.classes),
);
process.exit(process.exitCode ?? 0);
