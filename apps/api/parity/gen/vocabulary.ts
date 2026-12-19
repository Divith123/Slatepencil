// tsx parity/gen/vocabulary.ts
//
// What an institution calls things, and saying a template in those words, run through the real
// legacy functions (`@repo/shared/institution`).
import { phrase } from "../../../../apps/web/src/lib/institution/vocabulary/phrase.ts";
import { termsFor, termsOfWorkspace } from "../../../../apps/web/src/lib/institution/terms.ts";
import { writeFixture } from "../lib/emit.ts";
import type { Rng } from "../lib/prng.ts";

const TYPES = ["school", "college", "university", "training", "other", "bogus", "", null];
const KINDS = [
  "k12",
  "primary",
  "preschool",
  "special",
  "religious",
  "degree-college",
  "junior-college",
  "community-college",
  "polytechnic",
  "university",
  "affiliating-university",
  "open-university",
  "coaching",
  "skills",
  "language",
  "arts-academy",
  "sports-academy",
  "other",
  "",
  null,
  "nope",
];
const COUNTRIES = [
  "IN",
  "in",
  " us ",
  "GB",
  "US",
  "CA",
  "AU",
  "NG",
  "KE",
  "AE",
  "SA",
  "PH",
  "DE",
  "FR",
  "JP",
  "ZA",
  "LK",
  "NP",
  "PK",
  "BD",
  "",
  null,
  "XX",
  "SG",
  "EG",
  "JM",
  "KR",
];
const TERMS = ["annual", "term", "semester", "trimester", "quarter", "module", "", "bogus", null];

function profile(r: Rng) {
  return {
    type: r.pick(TYPES),
    institutionKind: r.pick(KINDS),
    countryCode: r.pick(COUNTRIES),
    registration: r.chance(0.2)
      ? r.pick([null, 5, [], "x"])
      : {
          termSystem: r.pick(TERMS),
          levels: r.pick([["primary"], [], ["bachelor", 5], "x", null]),
        },
  };
}

const CONCEPTS = [
  "person",
  "group",
  "section",
  "guardian",
  "staff",
  "subject",
  "lead",
  "notice",
  "period",
  "parent",
  "institution",
  "head",
  "exam",
  "academicYear",
  "term",
  "reportCard",
  "idNumber",
  "joined",
  "joinDate",
  "admissions",
  "leads",
];
const cap = (s: string) => s[0]!.toUpperCase() + s.slice(1);

function template(r: Rng): string {
  const parts: string[] = [];
  for (let n = r.int(0, 4); n > 0; n--) {
    const concept = r.pick(CONCEPTS);
    const form = r.int(0, 9);
    parts.push(
      form === 0
        ? `{${concept}}`
        : form === 1
          ? `{${cap(concept)}}`
          : form === 2
            ? `{${concept}.many}`
            : form === 3
              ? `{${cap(concept)}.many}`
              : form === 4
                ? `{a ${concept}}`
                : form === 5
                  ? `{A ${concept}}`
                  : form === 6
                    ? `{an ${concept}}`
                    : form === 7
                      ? `{${concept}.few}`
                      : form === 8
                        ? r.pick([
                            "{{",
                            "}}",
                            "{nonsense}",
                            "{}",
                            "{ a person}",
                            "{a  person}",
                            "{Person.Many}",
                            "{a person.many}",
                            "{person",
                            "person}",
                          ])
                        : `{${cap(concept)}} name`,
    );
    parts.push(r.pick([" ", ", ", " and ", "", "\n"]));
  }
  return parts.join("");
}

writeFixture(
  "vocabulary_phrase",
  "packages/shared/src/institution/vocabulary/phrase.ts",
  (r) => ({ profile: profile(r), template: template(r) }),
  (i) => {
    const terms = termsOfWorkspace({
      type: i.profile.type,
      institutionKind: i.profile.institutionKind,
      countryCode: i.profile.countryCode,
      registration: i.profile.registration,
    });
    try {
      return { ok: phrase(i.template, terms) };
    } catch {
      return { err: true };
    }
  },
  1200,
);

writeFixture(
  "vocabulary_terms",
  "packages/shared/src/institution/terms.ts",
  (r) => ({ profile: profile(r) }),
  (i) => {
    const t = termsOfWorkspace({
      type: i.profile.type,
      institutionKind: i.profile.institutionKind,
      countryCode: i.profile.countryCode,
      registration: i.profile.registration,
    });
    const words = Object.fromEntries(
      CONCEPTS.map((c) => [
        c,
        typeof (t as never)[c] === "string" ? (t as never)[c] : (t as never)[c],
      ]),
    );
    return { words };
  },
  600,
);

void termsFor;
