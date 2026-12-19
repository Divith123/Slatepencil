// Run with parity/legacy as the working directory (`cd parity/legacy && tsx ../gen/hostel-dto.ts`):
// the legacy request classes are decorated, and tsx reads the decorator settings from there.
import { SYNTHETIC_ENV } from "../legacy/test/support/synthetic-env.ts";
import { writeFixtureAsync } from "../lib/emit.ts";
import type { Rng } from "../lib/prng.ts";

Object.assign(process.env, SYNTHETIC_ENV);
const { requestValidation } = await import("../legacy/src/shared/pipes/validation.pipe.ts");
const { IdDto } = await import("../legacy/src/shared/dto/shared.dto.ts");
const dto = await import("../legacy/src/hostel/dto/hostel.dto.ts");

const pipe = requestValidation();
const BODIES = {
  building_body: dto.BuildingBody,
  building_changes: dto.BuildingChanges,
  room_body: dto.RoomBody,
  room_changes: dto.RoomChanges,
  bed_body: dto.BedBody,
  bed_changes: dto.BedChanges,
  check_in_body: dto.CheckInBody,
  move_body: dto.MoveBody,
  check_out_body: dto.CheckOutBody,
  roll_mark_body: dto.RollMarkBody,
  leave_body: dto.LeaveBody,
  leave_decision_body: dto.LeaveDecisionBody,
  id: IdDto,
} as const;
const QUERIES = {
  stays_query: dto.StaysQueryDto,
  candidates_query: dto.CandidatesQueryDto,
  roll_call_query: dto.RollCallQueryDto,
  leaves_query: dto.LeavesQueryDto,
} as const;
type Name = keyof typeof BODIES | keyof typeof QUERIES;

const ID = "3f2c1a9e-0000-4000-8000-000000000001";
const text =
  (max: number, words: readonly string[] = ["North", "  Block A  ", "a\u00a0b"]) =>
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
const bool = (r: Rng): unknown => r.pick([true, false, "true", "false", 1, 0, null, "yes", [], {}]);
const odd = (r: Rng): unknown => r.pick([null, 5, 0, -1, 3.5, true, false, {}, [], ["a"], [1]]);
const oneOf =
  (valid: readonly string[]) =>
  (r: Rng): unknown =>
    r.chance(0.7)
      ? r.pick(valid)
      : r.pick(["", "Present", "other", " ", valid[0] + " ", ID, 5, null]);
const number = (r: Rng): unknown =>
  r.pick([
    "3",
    "abc",
    3.5,
    "3.5",
    true,
    false,
    "",
    " ",
    null,
    [],
    [2],
    "1e2",
    {},
    0,
    "0",
    1,
    -1,
    -5,
    -6,
    20,
    21,
    99,
    100,
    "0x10",
    " 7 ",
    "Infinity",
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
  name: text(80),
  code: text(12, ["n1", "BLK", " a2 "]),
  wardenName: text(80, ["Mr Rao"]),
  wardenPhone: text(40, ["98450 11122"]),
  active: bool,
  buildingId: uuid,
  label: text(20, ["101", "A", " 7 "]),
  floor: number,
  beds: number,
  roomId: uuid,
  studentId: uuid,
  bedId: uuid,
  startedOn: day,
  endedOn: day,
  q: text(80, ["asha", "GF-201"]),
  show: oneOf(["current", "all", "inside"]),
  status: oneOf(["present", "absent", "requested", "approved", "rejected", "cancelled"]),
  note: text(300, ["Asleep", "Went home"]),
  leavesOn: day,
  returnsOn: day,
  reason: text(300, ["Family function"]),
  collectedBy: text(120, ["Father"]),
  decision: oneOf(["approve", "reject"]),
  id: uuid,
  unknown: text(10),
};
const GOOD: Record<string, (r: Rng) => unknown> = {
  name: (r) => r.pick(["North", "  Block A  ", "South wing"]),
  code: (r) => r.pick(["n1", "BLK", " a2 "]),
  wardenName: (r) => r.pick(["Mr Rao", ""]),
  wardenPhone: (r) => r.pick(["98450 11122", ""]),
  active: (r) => r.pick([true, false]),
  buildingId: () => ID,
  label: (r) => r.pick(["101", "A", " 7 "]),
  floor: (r) => r.pick([0, 3, -5, 99, "2"]),
  beds: (r) => r.pick([0, 4, 20, "6"]),
  roomId: () => ID,
  studentId: () => ID,
  bedId: () => ID,
  startedOn: (r) => r.pick(["2026-11-06", ""]),
  endedOn: (r) => r.pick(["2026-11-06", ""]),
  status: (r) => r.pick(["present", "absent"]),
  note: (r) => r.pick(["Asleep", ""]),
  leavesOn: (r) => r.pick(["2026-11-06", "2027-01-31"]),
  returnsOn: (r) => r.pick(["2026-11-09", "2027-02-02"]),
  reason: (r) => r.pick(["Family function", ""]),
  collectedBy: (r) => r.pick(["Father", ""]),
  decision: (r) => r.pick(["approve", "reject"]),
  id: () => ID,
};
const OF: Record<Name, readonly string[]> = {
  building_body: ["name", "code", "wardenName", "wardenPhone", "active", "unknown"],
  building_changes: ["name", "code", "wardenName", "wardenPhone", "active", "unknown"],
  room_body: ["buildingId", "label", "floor", "beds", "active", "unknown"],
  room_changes: ["label", "floor", "active", "unknown"],
  bed_body: ["roomId", "label", "unknown"],
  bed_changes: ["label", "active", "unknown"],
  check_in_body: ["studentId", "bedId", "startedOn", "unknown"],
  move_body: ["bedId", "unknown"],
  check_out_body: ["endedOn", "unknown"],
  roll_mark_body: ["studentId", "status", "note", "unknown"],
  leave_body: ["studentId", "leavesOn", "returnsOn", "reason", "collectedBy", "unknown"],
  leave_decision_body: ["decision", "note", "unknown"],
  id: ["id", "unknown"],
  stays_query: ["buildingId", "studentId", "q", "show", "limit", "offset", "unknown"],
  candidates_query: ["q", "unknown"],
  roll_call_query: ["buildingId", "unknown"],
  leaves_query: ["status", "studentId", "limit", "offset", "unknown"],
};

const wholeBodies: unknown[] = [null, undefined, [], [1], "x", 5, true];

/** Bodies that reach a sentence the random fields reach too rarely: the rest of the body is in order. */
const EDGES: Partial<Record<Name, Record<string, unknown>[]>> = {
  room_body: [{ floor: 2.5 }, { floor: "abc" }, { beds: 2.5 }, { beds: 21 }],
  room_changes: [{ floor: 2.5 }, { floor: "abc" }, { floor: 100 }, { floor: -6 }],
};

await writeFixtureAsync(
  "hostel_dto",
  "legacy/src/hostel/dto/hostel.dto.ts",
  (r) => {
    const name = r.pick(Object.keys(OF) as Name[]);
    const isQuery = name in QUERIES;
    if (!isQuery && r.chance(0.04)) return { dto: name, body: r.pick(wholeBodies) };
    const body: Record<string, unknown> = {};
    const good = !isQuery && r.chance(0.55);
    for (const key of OF[name]) {
      if (!r.chance(good ? 0.8 : 0.65)) continue;
      if (isQuery) {
        body[key] =
          key === "limit" || key === "offset" ? pageText(r) : String(FIELDS[key]?.(r) ?? "");
      } else if (good && key !== "unknown" && GOOD[key]) {
        body[key] = GOOD[key]!(r);
      } else {
        body[key] = r.chance(0.1) ? odd(r) : (FIELDS[key] ?? text(10))(r);
      }
    }
    if (good && r.chance(0.35)) {
      const keys = OF[name].filter((k) => k !== "unknown");
      body[r.pick(keys)] = (FIELDS[r.pick(keys)] ?? text(10))(r);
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
  1800,
);
