// Run with parity/legacy as the working directory (`cd parity/legacy && tsx ../gen/gate-dto.ts`):
// the legacy request classes are decorated, and tsx reads the decorator settings from there.
import { SYNTHETIC_ENV } from "../legacy/test/support/synthetic-env.ts";
import { writeFixtureAsync } from "../lib/emit.ts";
import type { Rng } from "../lib/prng.ts";

Object.assign(process.env, SYNTHETIC_ENV);
const { requestValidation } = await import("../legacy/src/shared/pipes/validation.pipe.ts");
const dto = await import("../legacy/src/gate/dto/gate.dto.ts");

const pipe = requestValidation();
const BODIES = {
  walkIn: dto.WalkInBody,
  arrive: dto.ArriveBody,
  signOut: dto.SignOutBody,
  appointment: dto.AppointmentBody,
  release: dto.ReleaseBody,
  resolve: dto.ResolveBody,
  permission: dto.PermissionBody,
  revoke: dto.RevokeBody,
  child: dto.ChildBody,
} as const;
const QUERIES = {
  visits: dto.VisitsQueryDto,
  appointments: dto.AppointmentsQueryDto,
  lookup: dto.LookupQueryDto,
  log: dto.LogQueryDto,
  permissions: dto.PermissionsQueryDto,
  children: dto.ChildrenQueryDto,
} as const;
type Name = keyof typeof BODIES | keyof typeof QUERIES;

const ID = "3f2c1a9e-0000-4000-8000-000000000001";
/** Text around a limit: empty, blank, padded, at the limit, one over, emoji, and an ordinary word. */
const text =
  (max: number, words: readonly string[] = ["Ravi Menon", "  Meena  ", "a\u00a0b"]) =>
  (r: Rng): unknown =>
    r.chance(0.45)
      ? r.pick(words)
      : r.pick([
          "",
          " ",
          "x".repeat(max),
          "x".repeat(max + 1),
          ` ${"x".repeat(max)} `,
          "😀".repeat(max),
          "😀".repeat(max + 1),
          "❤\ufe0f".repeat(max),
          "\u2028x\u2028",
        ]);
const uuid = (r: Rng): unknown =>
  r.chance(0.7)
    ? ID
    : r.pick([ID.toUpperCase(), "not-a-uuid", "", " ", "3f2c1a9e-0000-4000-8000-00000000000"]);
const day = (r: Rng): unknown =>
  r.chance(0.6)
    ? r.pick(["2026-11-06", "2026-12-31", "2026-02-30", "2026-13-45"])
    : r.pick([
        "",
        "2026-1-06",
        " 2026-11-06",
        "2026-11-06\n",
        "2026-11-06T10:00",
        "20261106",
        "x".repeat(10),
      ]);
const time = (r: Rng): unknown =>
  r.chance(0.6)
    ? r.pick(["08:30", "00:00", "23:59", "15:30"])
    : r.pick(["", "8:30", "24:00", "12:60", " 09:00", "09:00 ", "x".repeat(5), "08:30:00"]);
const bool = (r: Rng): unknown => r.pick([true, false, "true", "false", 1, 0, null, "yes", [], {}]);
const odd = (r: Rng): unknown => r.pick([null, 5, 0, -1, 3.5, true, false, {}, [], ["a"], [1]]);
const oneOf =
  (valid: readonly string[]) =>
  (r: Rng): unknown =>
    r.chance(0.7)
      ? r.pick(valid)
      : r.pick(["", "Allow", "other", " ", valid[0] + " ", ID, 5, null]);
const weekdays = (r: Rng): unknown =>
  r.pick([
    1,
    127,
    62,
    0,
    128,
    -1,
    3.5,
    "5",
    "abc",
    "",
    " ",
    null,
    true,
    [],
    [3],
    "0x10",
    "1e2",
    2 ** 40,
  ]);
const pageText = (r: Rng): string =>
  r.pick([
    "",
    " ",
    "0",
    "1",
    "25",
    "100",
    "200",
    "201",
    "-1",
    "2.5",
    "abc",
    "1e2",
    "0x10",
    " 7 ",
    "Infinity",
  ]);

const FIELDS: Record<string, (r: Rng) => unknown> = {
  visitorName: text(80),
  visitorPhone: text(40, ["98450 11122"]),
  organisation: text(120, ["Verma & Co"]),
  purpose: text(200, ["Meeting", "Delivery"]),
  hostName: text(80, ["Principal"]),
  badgeNo: text(12, ["V-12", "b-7"]),
  idSeen: text(60, ["Driving licence"]),
  notes: text(300, ["Left a parcel"]),
  pass: text(40, ["7KQ2-M9XD-0123", "7kq2 m9xd 0123", "not a pass"]),
  q: text(80, ["asha", "GF-201", "ravi"]),
  show: oneOf(["inside", "all", "current"]),
  day,
  expectedOn: day,
  expectedFrom: time,
  expectedUntil: time,
  studentId: uuid,
  grantId: uuid,
  guardianId: uuid,
  name: text(80),
  relation: text(40, ["mother", "uncle"]),
  idChecked: bool,
  idNote: text(60, ["Aadhaar"]),
  resolution: oneOf(["released", "refused"]),
  note: text(300, ["Court order", "Mother phoned"]),
  kind: oneOf(["visit.in", "release.refused", "permission.added", "pass.used"]),
  effect: oneOf(["allow", "deny"]),
  personName: text(80),
  phone: text(40, ["98450 11122"]),
  idHint: text(120, ["Aadhaar ending 4821"]),
  validFrom: day,
  validUntil: day,
  weekdays,
  fromTime: time,
  untilTime: time,
  unknown: text(10),
};
/** Values the DTOs accept, so a body gets past its first fields often enough to test the rest. */
const GOOD: Record<string, (r: Rng) => unknown> = {
  visitorName: (r) => r.pick(["Ravi Menon", "  Esha Rao ", "Anil Verma"]),
  visitorPhone: (r) => r.pick(["98450 11122", " 555 ", ""]),
  organisation: (r) => r.pick(["Verma & Co", ""]),
  purpose: (r) => r.pick(["Meeting", "Delivery", "  Audit "]),
  hostName: (r) => r.pick(["Principal", ""]),
  badgeNo: (r) => r.pick(["V-12", "b-7", ""]),
  idSeen: (r) => r.pick(["Driving licence", ""]),
  notes: (r) => r.pick(["Left a parcel", ""]),
  pass: (r) => r.pick(["7KQ2-M9XD-0123", "7kq2 m9xd 0123", " x "]),
  expectedOn: (r) => r.pick(["2026-11-06", "2027-01-31"]),
  expectedFrom: (r) => r.pick(["08:30", "", "15:00"]),
  expectedUntil: (r) => r.pick(["09:30", "", "16:00"]),
  studentId: () => ID,
  grantId: (r) => r.pick([ID, ""]),
  guardianId: (r) => r.pick([ID, ""]),
  name: (r) => r.pick(["Meena Nair", " Meena ", ""]),
  relation: (r) => r.pick(["mother", "uncle", ""]),
  idChecked: (r) => r.pick([true, false]),
  idNote: (r) => r.pick(["Aadhaar", ""]),
  resolution: (r) => r.pick(["released", "refused"]),
  note: (r) => r.pick(["Court order", "  Mother phoned ", "x".repeat(300)]),
  effect: (r) => r.pick(["allow", "deny"]),
  personName: (r) => r.pick(["Meena Nair", "Uncle U", ""]),
  phone: (r) => r.pick(["98450 11122", ""]),
  idHint: (r) => r.pick(["Aadhaar ending 4821", ""]),
  validFrom: (r) => r.pick(["2026-11-06", ""]),
  validUntil: (r) => r.pick(["2026-12-31", ""]),
  weekdays: (r) => r.pick([1, 62, 127, "5", " 7 "]),
  fromTime: (r) => r.pick(["08:00", ""]),
  untilTime: (r) => r.pick(["15:00", ""]),
};
const OF: Record<Name, readonly string[]> = {
  walkIn: [
    "visitorName",
    "visitorPhone",
    "organisation",
    "purpose",
    "hostName",
    "badgeNo",
    "idSeen",
    "notes",
    "unknown",
  ],
  arrive: ["pass", "badgeNo", "idSeen", "unknown"],
  signOut: ["notes", "unknown"],
  appointment: [
    "visitorName",
    "visitorPhone",
    "organisation",
    "purpose",
    "hostName",
    "expectedOn",
    "expectedFrom",
    "expectedUntil",
    "unknown",
  ],
  release: ["studentId", "grantId", "name", "relation", "idChecked", "idNote", "unknown"],
  resolve: ["resolution", "note", "unknown"],
  permission: [
    "studentId",
    "effect",
    "guardianId",
    "personName",
    "relation",
    "phone",
    "idHint",
    "note",
    "validFrom",
    "validUntil",
    "weekdays",
    "fromTime",
    "untilTime",
    "unknown",
  ],
  revoke: ["note", "unknown"],
  child: ["studentId", "unknown"],
  visits: ["q", "show", "limit", "offset", "unknown"],
  appointments: ["day", "unknown"],
  lookup: ["q", "unknown"],
  log: ["kind", "limit", "offset", "unknown"],
  permissions: ["studentId", "q", "show", "limit", "offset", "unknown"],
  children: ["q", "unknown"],
};

const wholeBodies: unknown[] = [null, undefined, [], [1], "x", 5, true];

/** Bodies that reach a sentence the random fields reach too rarely: the rest of the body is in order. */
const EDGES: Partial<Record<Name, Record<string, unknown>[]>> = {
  permission: [
    { weekdays: 3.5 },
    { weekdays: "2.5" },
    { weekdays: 0 },
    { weekdays: 200 },
    { validFrom: "2026-11-06", validUntil: "2026-1-06" },
    { validFrom: "2026-1-06" },
  ],
};

await writeFixtureAsync(
  "gate_dto",
  "legacy/src/gate/dto/gate.dto.ts",
  (r) => {
    const name = r.pick(Object.keys(OF) as Name[]);
    const isQuery = name in QUERIES;
    if (!isQuery && r.chance(0.04)) return { dto: name, body: r.pick(wholeBodies) };
    const body: Record<string, unknown> = {};
    const good = !isQuery && r.chance(0.55);
    for (const key of OF[name]) {
      if (!r.chance(good ? 0.8 : 0.65)) continue;
      if (isQuery) {
        // A query string holds text only.
        body[key] =
          key === "limit" || key === "offset" ? pageText(r) : String(FIELDS[key]?.(r) ?? "");
      } else if (good && key !== "unknown" && GOOD[key]) {
        body[key] = GOOD[key]!(r);
      } else {
        body[key] = r.chance(0.1) ? odd(r) : (FIELDS[key] ?? text(10))(r);
      }
    }
    if (good) {
      // One field of a good body goes wrong, now and then, so each sentence is reached with the rest in order.
      const keys = OF[name].filter((k) => k !== "unknown");
      if (r.chance(0.35)) body[r.pick(keys)] = (FIELDS[r.pick(keys)] ?? text(10))(r);
    }
    if (good && r.chance(0.2)) Object.assign(body, r.pick(EDGES[name] ?? [{}]));
    return { dto: name, body };
  },
  async (input) => {
    const isQuery = input.dto in QUERIES;
    const metatype = isQuery
      ? QUERIES[input.dto as keyof typeof QUERIES]
      : BODIES[input.dto as keyof typeof BODIES];
    try {
      const value = await pipe.transform(input.body, {
        type: isQuery ? "query" : "body",
        metatype,
      });
      return { ok: JSON.parse(JSON.stringify(value ?? null)) as unknown };
    } catch (e) {
      return { err: (e as Error).message };
    }
  },
  1500,
);
