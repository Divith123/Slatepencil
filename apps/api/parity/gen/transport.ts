// Transport's reading rules, run by the real legacy code: how a vehicle and a route are read from
// what a request said (`TransportService.readVehicle`, `.readRoute`) and how a route's stops are
// written (`writeStops`, against a recording transaction).
import { SYNTHETIC_ENV } from "../legacy/test/support/synthetic-env.ts";
import { writeFixture, writeFixtureAsync } from "../lib/emit.ts";

// The legacy code loads the API's configuration when imported: give it the synthetic environment first.
Object.assign(process.env, SYNTHETIC_ENV);
const { PgDialect } = await import("../legacy/node_modules/drizzle-orm/pg-core/index.js");
const { TransportService } = await import("../legacy/src/transport/transport.service.ts");
const { writeStops } = await import("../legacy/src/transport/transport-stops.ts");

import type { Rng } from "../lib/prng.ts";

// `readVehicle` and `readRoute` are private methods that never touch the database.
const service = new TransportService(undefined as never) as unknown as {
  readVehicle(input: Record<string, unknown>): unknown;
  readRoute(input: Record<string, unknown>): unknown;
};

/** Text around a limit; a cut never falls inside an emoji, since `slice` there leaves half of one. */
const text =
  (max: number, words: readonly string[]) =>
  (r: Rng): unknown =>
    r.chance(0.5)
      ? r.pick(words)
      : r.pick([
          "",
          " ",
          "\n",
          "x".repeat(max),
          "x".repeat(max + 1),
          ` ${"x".repeat(max)} `,
          "😀".repeat(Math.floor(max / 2)),
          "😀".repeat(Math.floor(max / 2) + 1),
          `${"y".repeat(max - 2)}\u00a0\u00a0z`,
          "ǆ ß ﬁ ǰ ŉ",
          "a\u2028b",
          5,
          null,
          true,
          ["x"],
        ]);
const number = (r: Rng): unknown =>
  r.pick([
    30,
    1,
    999,
    0,
    -1,
    1000,
    45.5,
    "30",
    " 45 ",
    "abc",
    "",
    " ",
    "0x10",
    "1e2",
    "Infinity",
    null,
    true,
    false,
    2 ** 40,
    "-5",
    "0",
    "1e3",
    ".5",
    "5.",
  ]);
const fee = (r: Rng): unknown =>
  r.pick([
    0,
    2500,
    100_000_000,
    100_000_001,
    -1,
    25.5,
    "2500",
    " 12 ",
    "abc",
    "",
    null,
    true,
    "0x10",
    "1e8",
    "Infinity",
    2 ** 40,
  ]);
const flag = (r: Rng): unknown => r.pick([true, false, "true", 1, 0, null, "yes"]);
const id = (r: Rng): unknown =>
  r.pick(["3f2c1a9e-0000-4000-8000-000000000001", "", " ", "veh-1", null, 5, true]);

/** Each key is present with some probability; an absent key is `undefined` in the legacy. */
function body(
  r: Rng,
  fields: Record<string, (r: Rng) => unknown>,
  present = 0.7,
): Record<string, unknown> {
  const out: Record<string, unknown> = {};
  for (const [key, make] of Object.entries(fields)) if (r.chance(present)) out[key] = make(r);
  return out;
}

writeFixture(
  "transport_read_vehicle",
  "legacy/src/transport/transport.service.ts",
  (r) => ({
    input: body(
      r,
      {
        name: text(80, ["Bus 1", "  Bus   2  ", "Van", "a\u00a0b"]),
        registrationNumber: text(20, ["ka-01-ab-1234", " KA 02 ", "mh 12 ß"]),
        capacity: number,
        driverName: text(80, ["Mr Rao", "  Mr   Rao "]),
        driverPhone: text(40, ["98450 11122", " 555 "]),
        attendantName: text(80, ["Mrs Devi", ""]),
        accessible: flag,
        active: flag,
      },
      0.8,
    ),
  }),
  (i) => service.readVehicle(i.input),
  600,
);

writeFixture(
  "transport_read_route",
  "legacy/src/transport/transport.service.ts",
  (r) => ({
    input: body(
      r,
      {
        name: text(120, ["North loop", "  East   side  ", "a\u00a0b"]),
        code: text(12, ["n1", "R-2", " a ", "ß-1"]),
        vehicleId: id,
        monthlyFee: fee,
        active: flag,
      },
      0.8,
    ),
  }),
  (i) => service.readRoute(i.input),
  600,
);

// Stops ---------------------------------------------------------------------------------------------
const HAVE = ["s1", "s2", "s3", "s4", "s5"];
const time = (r: Rng): unknown =>
  r.pick([
    "07:30",
    "00:00",
    "23:59",
    " 08:15 ",
    "7:30",
    "24:00",
    "12:60",
    "",
    " ",
    "08:30:00",
    730,
    null,
    true,
    "\u00a007:30\u00a0",
  ]);
const stop = (r: Rng): Record<string, unknown> =>
  body(
    r,
    {
      id: (q) => q.pick([...HAVE, "zz", "", null, 5, "s1"]),
      name: text(80, ["Gate", "  Main   road ", "Stop 9", "a\u00a0b"]),
      pickupTime: time,
      dropTime: time,
    },
    0.6,
  );

const dialect = new PgDialect();
type Where = Parameters<typeof dialect.sqlToQuery>[0];

await writeFixtureAsync(
  "transport_write_stops",
  "legacy/src/transport/transport-stops.ts",
  (r) => ({
    have: HAVE.filter(() => r.chance(0.7)),
    asked: r.chance(0.85)
      ? Array.from({ length: r.pick([0, 1, 2, 3, 5, 12, 40, 41, 45]) }, () => stop(r))
      : r.pick(["x", {}, null, 5, true, ""]),
  }),
  async (input) => {
    const ops: unknown[] = [];
    const tx = {
      select: () => ({
        from: () => ({ where: async () => input.have.map((one) => ({ id: one })) }),
      }),
      delete: () => ({
        where: async (where: Where) => {
          const { params } = dialect.sqlToQuery(where);
          ops.push({ op: "delete", route: params[0], kept: params.slice(1) });
        },
      }),
      update: () => ({
        set: (values: unknown) => ({
          where: async (where: Where) => {
            ops.push({ op: "update", id: dialect.sqlToQuery(where).params[0], values });
          },
        }),
      }),
      insert: () => ({
        values: async (values: Record<string, unknown>) => {
          const { id: _made, ...rest } = values;
          ops.push({ op: "insert", values: rest });
        },
      }),
    };
    await writeStops(tx as never, "route-1", "w-1", input.asked);
    return JSON.parse(JSON.stringify(ops)) as unknown;
  },
  600,
);
