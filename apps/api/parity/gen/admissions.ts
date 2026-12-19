// The admissions rules against the real legacy functions: the road an application takes, the
// papers asked for, and the words of a list's filters.
import { SYNTHETIC_ENV } from "../legacy/test/support/synthetic-env.ts";
import { writeFixture } from "../lib/emit.ts";
import type { Rng } from "../lib/prng.ts";

Object.assign(process.env, SYNTHETIC_ENV);
const stagesModule = await import("../legacy/src/admissions/stages.ts");
const { defaultChecklist, cleanPaperName } = await import("../legacy/src/admissions/checklist.ts");
const { sourcesIn } = await import("../legacy/src/admissions/leads-query.ts");
const { readApplicantSort } = await import("../legacy/src/admissions/applicant-sort.ts");
const { applicantChanges } = await import("../legacy/src/records/changes/applicant-changes.ts");
const { describeChanges } = await import("../legacy/src/records/changes/student-changes.ts");

const { STAGES, whyNot, effectsOf, nextStages, canMove, isOpen, isStage, hasSeat, seatsLeft } =
  stagesModule;
const LEGACY = "legacy/src/admissions/";

const stage = (r: Rng): string => r.pick(STAGES);
const phones = ["", " ", "98765 43210", "\u00a0", "+919876543210"];
const reasons = ["", " ", "Too far", "\u2028", "x"];

writeFixture(
  "admissions_why_not",
  `${LEGACY}stages.ts#whyNot`,
  (r) => ({
    from: stage(r),
    to: r.chance(0.9) ? stage(r) : "nonsense",
    facts: {
      firstName: "Asha",
      phone: r.pick(phones),
      email: r.pick(phones),
      guardianName: "Meera",
      classId: r.chance(0.7) ? "c1" : null,
      offerSectionId: r.chance(0.6) ? "s1" : null,
      totalDocuments: r.pick([0, 1, 5]),
      unverifiedDocuments: r.pick([0, 1, 3, 5]),
    },
    reason: r.pick(reasons),
  }),
  (i) => ({ refused: whyNot(i.from as never, i.to as never, i.facts as never, i.reason) }),
);

writeFixture(
  "admissions_effects",
  `${LEGACY}stages.ts#effectsOf`,
  (r) => ({ from: stage(r), to: stage(r), today: "2026-11-06" }),
  (i) => ({
    effects: effectsOf(i.from as never, i.to as never, i.today),
    next: nextStages(i.from as never),
    can: canMove(i.from as never, i.to as never),
    open: isOpen(i.from as never),
  }),
);

writeFixture(
  "admissions_seats",
  `${LEGACY}stages.ts#hasSeat`,
  (r) => ({
    capacity: r.chance(0.2) ? null : r.int(0, 40),
    students: r.int(0, 45),
    offers: r.int(0, 10),
  }),
  (i) => ({
    left: seatsLeft(i.capacity, i.students, i.offers),
    has: hasSeat(i.capacity, i.students, i.offers),
  }),
);

const words = ["school", "college", "university", "training", "other", "", "SCHOOL"];
writeFixture(
  "admissions_checklist",
  `${LEGACY}checklist.ts`,
  (r) => ({
    kind: r.pick(words),
    paper: r.pick([
      "Birth certificate",
      "  Birth \n certificate ",
      "",
      "   ",
      "x".repeat(80),
      "x".repeat(81),
      ` ${"x".repeat(79)}  y`,
      "😀".repeat(40),
      "😀".repeat(41),
      "a\u00a0\u2028b",
    ]),
    word: stage(r),
  }),
  (i) => ({
    checklist: [...defaultChecklist(i.kind)],
    paper: cleanPaperName(i.paper),
    stage: isStage(i.word),
  }),
);

const lists = [
  "",
  "phone",
  "walk-in, website",
  "nonsense",
  "campaign,other,referral",
  "PHONE",
  " other ,phone",
  "phone,phone",
];
const sorts = [
  "",
  "name",
  "-name",
  "stage",
  "-stage",
  "class",
  "source",
  "-source",
  "enquired",
  "-enquired",
  "applied",
  "phone",
  "-phone",
  "recent",
  "-recent",
  "nonsense",
  "-",
  "--name",
  " name",
];
writeFixture(
  "admissions_query",
  `${LEGACY}{leads-query,applicant-sort}.ts`,
  (r) => ({ sources: r.pick(lists), sort: r.pick(sorts) }),
  (i) => ({
    sources: sourcesIn(i.sources),
    sort: readApplicantSort(i.sort),
  }),
);

// The timeline's words for an edit: what changed, and how it is said.
const pool = {
  firstName: ["Asha", "Asha", "Bala", " Asha "],
  lastName: ["Rao", "Iyer", "", "{Rao}"],
  gender: [null, "female", "male"],
  dateOfBirth: [null, "2014-03-05", "2013-01-01"],
  guardianName: ["Meera", "Meera", "Ravi", ""],
  guardianRelation: ["mother", "father", "guardian"],
  phone: ["", "9876543210", "+919876543210"],
  email: ["", "a@b.co", "c@d.co"],
  address: ["", "12 Main Road", " 12 Main Road "],
  className: ["", "Class 5", "Class 6", "{Class}"],
  source: ["walk-in", "phone", "website"],
  campaign: ["", "Open day", "Fair"],
  ownerName: ["", "Ms Iyer", "Mr Rao"],
};
const view = (r: Rng, base: Record<string, unknown> | null): Record<string, unknown> => {
  const out: Record<string, unknown> = {};
  for (const [key, values] of Object.entries(pool)) {
    out[key] = base !== null && r.chance(0.8) ? base[key] : r.pick(values as unknown[]);
  }
  return out;
};
writeFixture(
  "admissions_changes",
  "legacy/src/records/changes/{applicant,student}-changes.ts",
  (r) => {
    const before = view(r, null);
    return { before, after: view(r, before) };
  },
  (i) => {
    const changes = applicantChanges(i.before as never, i.after as never);
    return { changes, said: changes.length === 0 ? null : String(describeChanges(changes)) };
  },
  400,
);
