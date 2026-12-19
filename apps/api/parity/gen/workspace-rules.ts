// tsx parity/gen/workspace-rules.ts
//
// The rules for an institution's kind, registration, wizard answers and invitations, run through
// the real legacy functions (`@repo/shared/institution`, `onboarding/workspace-payload.ts`,
// `workspace/invitations/invitation-token.ts`).
import {
  readKind,
  kindOr,
  sanitizeRegistration,
  registrationProblems,
} from "../../../../apps/web/src/lib/institution/index.ts";
import { str, validate, SUBDOMAIN_RE } from "../legacy/src/onboarding/workspace-payload.ts";
import { parseEmails } from "../legacy/src/workspace/invitations/invitation-token.ts";
import { writeFixture } from "../lib/emit.ts";
import type { Rng } from "../lib/prng.ts";

const TYPES = ["school", "college", "university", "training", "other", "hospital", "", "School"];
const KINDS = [
  "k12",
  "primary",
  "special",
  "degree-college",
  "polytechnic",
  "university",
  "open-university",
  "coaching",
  "skills",
  "arts-academy",
  "other",
  "",
  "nonsense",
];

writeFixture(
  "workspace_kind",
  "packages/shared/src/institution/kinds.ts",
  (r) => ({
    type: r.pick(TYPES),
    kind: r.chance(0.15) ? r.pick([null, 5, undefined, {}]) : r.pick(KINDS),
  }),
  (i) => ({
    read: readKind(i.type, i.kind),
    or:
      typeof i.kind === "string" || i.kind == null
        ? kindOr(
            TYPES.includes(i.type) && i.type !== "hospital" && i.type !== "" && i.type !== "School"
              ? (i.type as "school")
              : "school",
            i.kind as string | null,
          )
        : "",
  }),
  300,
);

const texts = (r: Rng): string =>
  r.pick([
    "",
    " ",
    "  Greenfield  ",
    "Greenfield High School",
    "A",
    "ab",
    "IN",
    "in",
    "US",
    "I",
    "INX",
    "x".repeat(8),
    "x".repeat(9),
    "x".repeat(20),
    "x".repeat(21),
    "x".repeat(63),
    "x".repeat(64),
    "x".repeat(120),
    "x".repeat(121),
    "x".repeat(254),
    "x".repeat(255),
    "green-field",
    "-green",
    "green-",
    "Green",
    "a",
    "a-b-c",
    "😀😀",
    "asha@example.com",
    "asha@example",
    "#fff",
    "fff",
    "#ffff",
    "#GGGGGG",
    "ABCDEF",
    "#12345",
    "YYYY-MM-DD",
    "DD/MM/YYYY",
    "D/M/YY",
    "DD.MM.YYYY",
    "pro",
    "max",
    "free",
    "gold",
    "SAVE-20",
    "ab",
    "S",
    "a b",
  ]);

function registration(r: Rng): unknown {
  const kind = r.int(0, 7);
  if (kind === 0) return r.pick([null, 5, "x", [], undefined, true]);
  return {
    ...(r.chance(0.7)
      ? {
          governmentId: r.pick([
            "C-1234",
            " C-1234 ",
            "11 digits",
            "a#b",
            "",
            " ",
            "x".repeat(40),
            "x".repeat(41),
            "A.B/C-D",
            5,
            null,
          ]),
        }
      : {}),
    ...(r.chance(0.7)
      ? {
          levels: r.pick([
            ["primary", "primary", "bogus"],
            [],
            "primary",
            ["bachelor", 3, null, "master"],
            null,
            ["early", "doctoral"],
          ]),
        }
      : {}),
    ...(r.chance(0.7)
      ? { creditSystem: r.pick(["none", "ects", "bogus", "", 5, null, "credit-hours"]) }
      : {}),
    ...(r.chance(0.7)
      ? { termSystem: r.pick(["annual", "semester", "bogus", "", "Term", "module", 5]) }
      : {}),
  };
}

writeFixture(
  "workspace_registration",
  "packages/shared/src/institution/registration.ts",
  (r) => ({ value: registration(r) }),
  (i) => ({ kept: sanitizeRegistration(i.value), problems: registrationProblems(i.value) }),
  400,
);

/** One field of a section, present with probability `p`; the draw for presence comes first. */
function maybe(r: Rng, p: number, key: string, make: () => unknown): Record<string, unknown> {
  return r.chance(p) ? { [key]: make() } : {};
}

function section(r: Rng, make: () => Record<string, unknown>): unknown {
  const kind = r.int(0, 11);
  if (kind === 0) return undefined;
  if (kind === 1) return null;
  return make();
}

const validPayload = (r: Rng) => ({
  identity: {
    name: "Greenfield",
    subdomain: r.pick(["green-field", "a", "a1-b2"]),
    ...(r.chance(0.5) ? { registration: { governmentId: "C-1234" } } : {}),
  },
  location: { countryCode: r.pick(["IN", "US"]) },
  ...(r.chance(0.5) ? { people: { email: "asha@example.com" } } : {}),
  ...(r.chance(0.5) ? { configuration: { dateFormat: r.pick(["", "YYYY-MM-DD", "D/M/YY"]) } } : {}),
  ...(r.chance(0.5) ? { branding: { primaryColor: r.pick(["#fff", "ABCDEF", ""]) } } : {}),
  ...(r.chance(0.5) ? { plan: { promoCode: r.pick(["SAVE-20", "", "pro"]) } } : {}),
});

writeFixture(
  "workspace_payload",
  "legacy/src/onboarding/workspace-payload.ts",
  (r) =>
    r.chance(0.15)
      ? validPayload(r)
      : {
          identity: section(r, () =>
            Object.assign(
              {},
              maybe(r, 0.9, "name", () => texts(r)),
              maybe(r, 0.85, "subdomain", () => texts(r)),
              maybe(r, 0.5, "registration", () => registration(r)),
            ),
          ),
          location: section(r, () => maybe(r, 0.9, "countryCode", () => texts(r))),
          people: section(r, () => maybe(r, 0.6, "email", () => texts(r))),
          configuration: section(r, () =>
            maybe(r, 0.6, "dateFormat", () =>
              r.chance(0.2) ? r.pick([null, 5, undefined, ""]) : texts(r),
            ),
          ),
          branding: section(r, () => maybe(r, 0.6, "primaryColor", () => texts(r))),
          plan: section(r, () => maybe(r, 0.6, "promoCode", () => texts(r))),
        },
  (i) => ({ errors: validate(i as never) }),
  900,
);

writeFixture(
  "workspace_str",
  "legacy/src/onboarding/workspace-payload.ts",
  (r) => ({
    value: r.chance(0.2) ? r.pick([null, 5, undefined, true, {}, []]) : texts(r),
    max: r.pick([0, 1, 3, 8, 20, 63]),
    label: texts(r),
  }),
  (i) => ({ kept: str(i.value, i.max), label: SUBDOMAIN_RE.test(i.label) }),
  300,
);

const mails = [
  "A@x.io",
  " b@x.io ",
  "a@x.io",
  "nope",
  "",
  "  ",
  "c@x",
  "d @x.io",
  "e@@x.io",
  "F@X.IO",
  "x".repeat(250) + "@x.io",
  "g@x.i",
  "h@x.io\u00a0",
  "😀@x.io",
];
writeFixture(
  "workspace_emails",
  "legacy/src/workspace/invitations/invitation-token.ts",
  (r) => ({
    input: r.chance(0.15)
      ? r.pick([null, "a@x.io", 5, undefined, {}])
      : Array.from({ length: r.int(0, 6) }, () =>
          r.chance(0.1) ? r.pick([5, null, {}]) : r.pick(mails),
        ),
  }),
  (i) => parseEmails(i.input),
  400,
);
