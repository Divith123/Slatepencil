// The gate's rules, run by the real legacy functions: who may collect a child, the one decision a
// handover rests on, what a permission needs before it is saved, and a visitor's pass.
import { createHmac } from "node:crypto";
import {
  authorisedNow,
  barsNow,
  decideRelease,
  formatPass,
  holdMessage,
  nameKey,
  overstayed,
  passProblem,
  permissionProblems,
  readPass,
  samePerson,
  type HoldReason,
  type PickupGrant,
} from "../../../web/src/lib/domain/gate/index.ts";
import { longDate } from "../../../web/src/lib/domain/certificates/certificates.ts";
import { passHash, passTail } from "../legacy/src/gate/gate-pass.ts";
import { writeFixture } from "../lib/emit.ts";
import type { Rng } from "../lib/prng.ts";

const LEGACY = "packages/shared/src/gate/release.ts";
const ALPHABET = [..."0123456789ABCDEFGHJKMNPQRSTVWXYZ"];
const SPACES = [
  "",
  " ",
  "\t",
  "\n",
  "\u00a0",
  "\u2003",
  "\u3000",
  "\ufeff",
  "\u2028",
  "\u200b",
  "\u0085",
];

const letters = (r: Rng, n: number): string =>
  Array.from({ length: n }, () => r.pick(ALPHABET)).join("");
const pad = (n: number): string => String(n).padStart(2, "0");
const DAYS = [
  "2026-11-01",
  "2026-11-05",
  "2026-11-06",
  "2026-11-07",
  "2026-11-08",
  "2026-11-09",
  "2026-12-31",
  "2026-02-28",
];
const day = (r: Rng): string => r.pick(DAYS);
const clockTime = (r: Rng): string => `${pad(r.int(0, 23))}:${pad(r.pick([0, 15, 30, 45]))}`;

// A pass as someone typed it ----------------------------------------------------------------------
function typed(r: Rng): string {
  const pass = letters(r, r.pick([12, 12, 12, 12, 11, 13, 0, 4, 24]));
  const k = r.int(0, 11);
  switch (k) {
    case 0:
      return pass.toLowerCase();
    case 1:
      return pass.replace(/(.{4})/g, `$1${r.pick(["-", " ", " - ", "\t", "\u00a0"])}`);
    case 2:
      return pass.replace(/0/g, "O").replace(/1/g, r.pick(["I", "L", "l", "i"]));
    case 3:
      return `${r.pick(SPACES)}${pass}${r.pick(SPACES)}`;
    case 4:
      return pass.replace(/[A-Z]/, "U");
    case 5:
      return pass.replace(/[0-9A-Z]/, r.pick(["!", "é", "ß", "😀", "ǆ", "ı", "ſ"]));
    case 6:
      return `${pass}${r.pick(["ß", "ﬁ", "ǆ", "İ"])}`;
    case 7:
      return pass
        .toUpperCase()
        .split("")
        .join(r.pick(["-", " ", ""]));
    case 8:
      return r.pick([
        "",
        " ",
        "-",
        "7KQ2-M9XD-0123",
        "7kq2 m9xd 0123",
        "not a pass",
        "OIL0OIL0OIL0",
      ]);
    default:
      return pass;
  }
}
writeFixture(
  "gate_read_pass",
  "packages/shared/src/gate/visitors.ts",
  (r) => ({ text: typed(r) }),
  (i) => readPass(i.text),
);

writeFixture(
  "gate_format_pass",
  "packages/shared/src/gate/visitors.ts",
  (r) => ({ code: letters(r, r.pick([0, 1, 3, 4, 5, 8, 11, 12, 13, 16])) }),
  (i) => formatPass(i.code),
);

writeFixture(
  "gate_pass_problem",
  "packages/shared/src/gate/visitors.ts",
  (r) => ({
    status: r.pick(["expected", "expected", "used", "cancelled"]),
    expectedOn: day(r),
    today: day(r),
  }),
  (i) =>
    passProblem({ status: i.status as "expected", expectedOn: i.expectedOn }, i.today, longDate),
);

writeFixture(
  "gate_overstayed",
  "packages/shared/src/gate/visitors.ts",
  (r) => ({ arrivedDay: day(r), today: day(r) }),
  (i) => overstayed(i.arrivedDay, i.today),
);

writeFixture(
  "gate_pass_hash",
  "legacy/src/gate/gate-pass.ts",
  (r) => ({
    secret: r.pick([
      "secret",
      "a much longer server secret that is more than sixty-four characters long",
      "",
      "ünï-日本",
    ]),
    workspaceId: r.pick(["w-aaaaaaaa", "w-bbbbbbbb", "", "w-ü"]),
    pass: r.chance(0.9) ? letters(r, 12) : r.pick(["", "short", "x".repeat(40)]),
  }),
  (i) => {
    const hash = passHash(i.secret, i.workspaceId, i.pass);
    if (
      hash !==
      createHmac("sha256", i.secret).update(`gate-pass:${i.workspaceId}:${i.pass}`).digest("hex")
    ) {
      throw new Error("passHash is not the HMAC it says");
    }
    return hash;
  },
);

writeFixture(
  "gate_pass_tail",
  "legacy/src/gate/gate-pass.ts",
  (r) => ({ pass: letters(r, r.pick([12, 12, 12, 4, 3, 1, 0, 20])) }),
  (i) => passTail(i.pass),
);

// Names -------------------------------------------------------------------------------------------
const NAMES = [
  "Meena Nair",
  "meena  NAIR",
  "Meena Nair!",
  "  Meena\tNair  ",
  "MEENA NAIR",
  "Ravi",
  "Ravi K",
  "Åsa Öberg",
  "ÅSA ÖBERG",
  "Åsa Öberg",
  "ＭＥＥＮＡ",
  "ﬁona",
  "FIONA",
  "ǅ",
  "O'Neil",
  "O’Neil-Smith",
  "İstanbul",
  "ΟΔΟΣ",
  "οδος",
  "Σίσυφος",
  "Ⅻ",
  "①②",
  "٣٤٥",
  "x²",
  "e\u0301",
  "é",
  "你好 世界",
  "😀",
  "!!",
  " - ! ",
  "",
  " ",
  "a\u00a0b",
  "a\u2003\u3000b",
  "a\u200bb",
  "ǆ",
  "ß",
  "ẞ",
  "ǰ",
  "ᾳ",
  "Ａ Ｂ",
  "\u0085x",
];
const name = (r: Rng): string =>
  r.chance(0.8) ? r.pick(NAMES) : `${r.pick(NAMES)}${r.pick(SPACES)}${r.pick(NAMES)}`;

writeFixture(
  "gate_name_key",
  LEGACY,
  (r) => ({ name: name(r) }),
  (i) => nameKey(i.name),
  400,
);

const GUARDIANS = [null, null, "G1", "G2"];
const claimant = (r: Rng) => ({ name: name(r), guardianId: r.pick(GUARDIANS) });
writeFixture(
  "gate_same_person",
  LEGACY,
  (r) => {
    const a = claimant(r);
    const b = r.chance(0.35)
      ? { name: r.chance(0.5) ? a.name : name(r), guardianId: r.pick(GUARDIANS) }
      : claimant(r);
    return { a, b };
  },
  (i) => samePerson(i.a, i.b),
  400,
);

// Permissions and the moment -----------------------------------------------------------------------
function grant(r: Rng, id: string): PickupGrant {
  const limited = r.chance(0.5);
  const from = limited && r.chance(0.5) ? clockTime(r) : null;
  return {
    id,
    effect: r.chance(0.3) ? "deny" : "allow",
    personName: r.pick([
      "Meena Nair",
      "meena nair",
      "Ravi",
      "Uncle U",
      "Åsa Öberg",
      "ASA ÖBERG",
      "",
    ]),
    guardianId: r.pick(GUARDIANS),
    revoked: r.chance(0.15),
    validFrom: limited && r.chance(0.4) ? day(r) : null,
    validUntil: limited && r.chance(0.4) ? day(r) : null,
    weekdays: limited && r.chance(0.5) ? r.pick([1, 2, 62, 127, 64, 65, 31]) : null,
    fromTime: from,
    untilTime: limited && r.chance(0.5) ? clockTime(r) : null,
  };
}
const grants = (r: Rng): PickupGrant[] =>
  Array.from({ length: r.pick([0, 1, 2, 3, 4, 5]) }, (_, n) => grant(r, `g${n + 1}`));
const moment = (r: Rng) => ({ day: day(r), time: clockTime(r) });
const ids = (list: readonly PickupGrant[]): string[] => list.map((one) => one.id);

writeFixture(
  "gate_bars_now",
  LEGACY,
  (r) => ({ grants: grants(r), now: moment(r) }),
  (i) => ids(barsNow(i.grants, i.now)),
  400,
);
writeFixture(
  "gate_authorised_now",
  LEGACY,
  (r) => ({ grants: grants(r), now: moment(r) }),
  (i) => ids(authorisedNow(i.grants, i.now)),
  400,
);

// The decision at the gate ---------------------------------------------------------------------------
writeFixture(
  "gate_decide_release",
  LEGACY,
  (r) => {
    const list = grants(r);
    const picked =
      list.length > 0 && r.chance(0.55)
        ? r.pick(list).id
        : r.chance(0.1)
          ? r.pick(["g9", "zz"])
          : null;
    return {
      grants: list,
      grantId: picked,
      name: r.chance(0.5)
        ? r.pick(["", " ", "Meena Nair", "meena NAIR", "Ravi", "Uncle U", "Stranger", "ÅSA ÖBERG"])
        : name(r),
      idChecked: r.chance(0.8),
      registered: r.chance(0.9),
      alreadyOut: r.chance(0.1),
      holdOpen: r.chance(0.1),
      now: moment(r),
    };
  },
  (i) => decideRelease(i),
  1500,
);

const REASONS: HoldReason[] = [
  "not_registered",
  "barred",
  "already_out",
  "pending_hold",
  "not_authorised",
  "outside_window",
  "id_not_checked",
];
writeFixture(
  "gate_hold_message",
  LEGACY,
  (r) => ({
    reason: r.pick(REASONS),
    who: r.pick(["Meena Nair", "That person", "", "Åsa {x}", "O'Neil"]),
  }),
  (i) => holdMessage(i.reason, i.who),
);

// What a permission needs before it is saved ---------------------------------------------------------
const maybeDay = (r: Rng): string | null =>
  r.chance(0.5)
    ? null
    : r.pick([
        "2026-11-06",
        "2026-12-31",
        "2026-02-30",
        "2026-13-45",
        "2026-1-06",
        "",
        "2026-11-05",
        "2027-01-01",
      ]);
const maybeTime = (r: Rng): string | null =>
  r.chance(0.5) ? null : r.pick(["08:00", "15:30", "24:00", "12:60", "8:30", "", "15:00", "07:59"]);
writeFixture(
  "gate_permission_problems",
  LEGACY,
  (r) => ({
    effect: r.chance(0.8) ? r.pick(["allow", "deny"]) : r.pick(["", "maybe", "Allow", " deny"]),
    personName: r.pick(["Meena Nair", "", " ", "\u00a0", "Uncle U", "\ufeff x"]),
    note: r.pick(["", " ", "Court order", "\u2028", "Mother phoned"]),
    validFrom: maybeDay(r),
    validUntil: maybeDay(r),
    weekdays: r.chance(0.5) ? null : r.pick([1, 62, 127, 0, 128, -1, 255]),
    fromTime: maybeTime(r),
    untilTime: maybeTime(r),
  }),
  (i) => permissionProblems(i),
  500,
);
