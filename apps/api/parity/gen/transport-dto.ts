// Run with parity/legacy as the working directory (`cd parity/legacy && tsx ../gen/transport-dto.ts`):
// the legacy request classes are decorated, and tsx reads the decorator settings from there.
import { SYNTHETIC_ENV } from "../legacy/test/support/synthetic-env.ts";
import { writeFixtureAsync } from "../lib/emit.ts";
import type { Rng } from "../lib/prng.ts";

Object.assign(process.env, SYNTHETIC_ENV);
const { requestValidation } = await import("../legacy/src/shared/pipes/validation.pipe.ts");
const { IdDto } = await import("../legacy/src/shared/dto/shared.dto.ts");
const dto = await import("../legacy/src/transport/dto/transport.dto.ts");

const pipe = requestValidation();
const BODIES = {
  vehicle_body: dto.VehicleBody,
  vehicle_changes: dto.VehicleChanges,
  route_body: dto.RouteBody,
  route_changes: dto.RouteChanges,
  attach_body: dto.AttachBody,
  boarding_body: dto.BoardingBody,
  id: IdDto,
} as const;
const QUERIES = {
  allocations_query: dto.AllocationsQueryDto,
  roster_query: dto.RosterQueryDto,
} as const;
type Name = keyof typeof BODIES | keyof typeof QUERIES;

const ID = "3f2c1a9e-0000-4000-8000-000000000001";
const text =
  (max: number, words: readonly string[] = ["Bus 1", "  Van  ", "a\u00a0b"]) =>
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
const time = (r: Rng): unknown =>
  r.chance(0.6)
    ? r.pick(["07:30", "00:00", "23:59", "15:30"])
    : r.pick(["", "8:30", "24:00", "12:60", " 09:00", "09:00 ", "x".repeat(5), "08:30:00"]);
const bool = (r: Rng): unknown => r.pick([true, false, "true", "false", 1, 0, null, "yes", [], {}]);
const odd = (r: Rng): unknown => r.pick([null, 5, 0, -1, 3.5, true, false, {}, [], ["a"], [1]]);
const oneOf =
  (valid: readonly string[]) =>
  (r: Rng): unknown =>
    r.chance(0.7) ? r.pick(valid) : r.pick(["", "Drop", "other", " ", valid[0] + " ", ID, 5, null]);
const seats = (r: Rng): unknown =>
  r.pick([
    "30",
    "abc",
    30.5,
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
    999,
    1000,
    "0x10",
    " 7 ",
    "Infinity",
    2 ** 40,
  ]);
const fee = (r: Rng): unknown =>
  r.pick([
    "2500",
    "abc",
    25.5,
    true,
    "",
    " ",
    null,
    [],
    [2],
    {},
    0,
    "0",
    -1,
    100_000_000,
    100_000_001,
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
const stop = (r: Rng): unknown =>
  r.chance(0.7)
    ? {
        ...(r.chance(0.5) ? { id: r.chance(0.7) ? ID : "nope" } : {}),
        ...(r.chance(0.8) ? { name: text(80)(r) } : {}),
        ...(r.chance(0.6) ? { pickupTime: time(r) } : {}),
        ...(r.chance(0.6) ? { dropTime: time(r) } : {}),
      }
    : r.pick([null, 5, "x", [], [{}], true]);
const stops = (r: Rng): unknown =>
  r.chance(0.8)
    ? Array.from({ length: r.pick([0, 1, 2, 3, 5, 40, 41]) }, () => stop(r))
    : r.pick(["x", {}, null, 5, [null]]);

const FIELDS: Record<string, (r: Rng) => unknown> = {
  name: text(80),
  registrationNumber: text(20, ["ka-01-ab-1234", " KA 02 "]),
  capacity: seats,
  driverName: text(80, ["Mr Rao"]),
  driverPhone: text(40, ["98450 11122"]),
  attendantName: text(80, ["Mrs Devi"]),
  accessible: bool,
  active: bool,
  code: text(12, ["n1", "R-2", " a "]),
  vehicleId: uuid,
  monthlyFee: fee,
  stops,
  routeId: uuid,
  studentId: uuid,
  stopId: uuid,
  direction: oneOf(["pickup", "drop"]),
  status: oneOf(["boarded", "alighted", "absent"]),
  id: uuid,
  unknown: text(10),
};
const GOOD: Record<string, (r: Rng) => unknown> = {
  name: (r) => r.pick(["Bus 1", "  Van  ", "North loop", "x".repeat(80)]),
  registrationNumber: (r) => r.pick(["ka-01-ab-1234", " KA 02 "]),
  capacity: (r) => r.pick([30, 1, 999, "45", " 12 "]),
  driverName: (r) => r.pick(["Mr Rao", ""]),
  driverPhone: (r) => r.pick(["98450 11122", ""]),
  attendantName: (r) => r.pick(["Mrs Devi", ""]),
  accessible: (r) => r.pick([true, false]),
  active: (r) => r.pick([true, false]),
  code: (r) => r.pick(["n1", "R-2", " a "]),
  vehicleId: (r) => r.pick([ID, ""]),
  monthlyFee: (r) => r.pick([0, 2500, "1200", 100_000_000]),
  stops: (r) =>
    Array.from({ length: r.pick([0, 1, 3]) }, () => ({
      name: "Gate",
      pickupTime: "07:30",
      ...(r.chance(0.5) ? { dropTime: "15:30" } : {}),
    })),
  routeId: () => ID,
  studentId: () => ID,
  stopId: (r) => r.pick([ID, ""]),
  direction: (r) => r.pick(["pickup", "drop"]),
  status: (r) => r.pick(["boarded", "alighted", "absent"]),
  id: () => ID,
};
const OF: Record<Name, readonly string[]> = {
  vehicle_body: [
    "name",
    "registrationNumber",
    "capacity",
    "driverName",
    "driverPhone",
    "attendantName",
    "accessible",
    "active",
    "unknown",
  ],
  vehicle_changes: [
    "name",
    "registrationNumber",
    "capacity",
    "driverName",
    "driverPhone",
    "attendantName",
    "accessible",
    "active",
    "unknown",
  ],
  route_body: ["name", "code", "vehicleId", "monthlyFee", "active", "stops", "unknown"],
  route_changes: ["name", "code", "vehicleId", "monthlyFee", "active", "stops", "unknown"],
  attach_body: ["routeId", "studentId", "stopId", "unknown"],
  boarding_body: ["studentId", "direction", "status", "unknown"],
  id: ["id", "unknown"],
  allocations_query: ["routeId", "studentId", "limit", "offset", "unknown"],
  roster_query: ["direction", "unknown"],
};

const wholeBodies: unknown[] = [null, undefined, [], [1], "x", 5, true];

await writeFixtureAsync(
  "transport_dto",
  "legacy/src/transport/dto/transport.dto.ts",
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
