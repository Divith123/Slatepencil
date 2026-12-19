// Run with parity/legacy as the working directory (`cd parity/legacy && tsx ../gen/platform-dto.ts`):
// the legacy request classes are decorated, and tsx reads the decorator settings from there.
//
// The request bodies and query strings of the integrations, workflows and bulk modules, run
// through the legacy validation pipe on seeded input.
import { SYNTHETIC_ENV } from "../legacy/test/support/synthetic-env.ts";
import { writeFixtureAsync } from "../lib/emit.ts";
import type { Rng } from "../lib/prng.ts";

Object.assign(process.env, SYNTHETIC_ENV);
const { requestValidation } = await import("../legacy/src/shared/pipes/validation.pipe.ts");
const integrations = await import("../legacy/src/integrations/dto/integrations.dto.ts");
const workflows = await import("../legacy/src/workflows/dto/workflows.dto.ts");
const { ImportRowsBody } = await import("../legacy/src/shared/dto/shared.dto.ts");
const { StudentImportBody } = await import("../legacy/src/students/dto/students.dto.ts");

const pipe = requestValidation();
const UUID = "3f2c1a9e-0000-4000-8000-000000000001";
const x = (n: number) => "x".repeat(n);

const text =
  (...sizes: number[]) =>
  (r: Rng): unknown => {
    const roll = r.next();
    if (roll < 0.1) return r.pick(["", " ", "  x  ", "a\u00a0b", "\u2028x\u2028"]);
    if (roll < 0.35) return x(r.pick(sizes));
    if (roll < 0.4) return ` ${x(r.pick(sizes))} `;
    if (roll < 0.45) return "😀".repeat(r.pick(sizes));
    return r.pick([
      "Library sync",
      "CRM",
      "https://example.com/hook",
      "student.created",
      "Approve",
      "note",
    ]);
  };
const numbers = (r: Rng): unknown =>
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
    7,
    10,
    11,
    50,
    100,
    101,
    720,
    721,
    2 ** 40,
    "0x10",
    " 7 ",
    "Infinity",
  ]);
const strings = (r: Rng): unknown => {
  const roll = r.next();
  if (roll < 0.3) return r.pick([null, "abc", 5, true, {}, ["a", 1], [null]]);
  if (roll < 0.35) return Array.from({ length: r.pick([20, 21]) }, () => "a");
  return r.pick([
    [],
    ["a"],
    ["org.read", "students.read"],
    ["student.created"],
    ["a", "a"],
    ["x", "y", "z"],
  ]);
};
const objects = (r: Rng): unknown => {
  const roll = r.next();
  if (roll < 0.3) return r.pick([null, "x", 5, true, {}, [1], ["x"], [[]], [null]]);
  if (roll < 0.35) return Array.from({ length: r.pick([6, 7]) }, () => ({}));
  return r.pick([
    [],
    [{ name: "Head", roles: ["admin"] }],
    [{}, {}],
    [{ name: "a" }, { name: "b" }, { name: "c" }],
  ]);
};
const bool = (r: Rng): unknown => r.pick([true, false, "true", 1, 0, null, "", "false", [], {}]);
const uuid = (r: Rng): unknown =>
  r.chance(0.6) ? UUID : r.pick(["", "nope", UUID.toUpperCase(), 5, null, UUID.slice(1)]);
const day = (r: Rng): unknown =>
  r.pick(["2030-01-01", "2030-1-1", "abc", "", null, 5, "2030-01-01T00", "2030-02-30"]);
const choice =
  (...words: string[]) =>
  (r: Rng): unknown =>
    r.chance(0.7) ? r.pick(words) : r.pick(["", "other", 5, null, words[0]?.toUpperCase()]);
const q = (r: Rng): string =>
  r.pick(["", " ", "1", "25", "100", "101", "200", "201", "-1", "2.5", "abc", "0", "1e2"]);
const querySlot =
  (pool: string[]) =>
  (r: Rng): unknown =>
    r.chance(0.7) ? r.pick(pool) : q(r);

type Pool = (r: Rng) => unknown;
interface Dto {
  cls: new () => object;
  query: boolean;
  fields: Record<string, Pool>;
}
const DTOS: Record<string, Dto> = {
  client: {
    cls: integrations.ClientBody,
    query: false,
    fields: {
      name: text(159, 160, 161),
      description: text(599, 600, 601),
      scopes: strings,
      expiresOn: (r) => (r.chance(0.5) ? day(r) : text(9, 10, 11)(r)),
      ownerId: text(79, 80, 81),
    },
  },
  rotate: {
    cls: integrations.RotateKeyBody,
    query: false,
    fields: { expiresOn: (r) => (r.chance(0.5) ? day(r) : text(9, 10, 11)(r)) },
  },
  webhook: {
    cls: integrations.WebhookBody,
    query: false,
    fields: {
      name: text(159, 160, 161),
      url: text(999, 1000, 1001),
      events: strings,
      ownerId: text(79, 80, 81),
    },
  },
  deliveries: {
    cls: integrations.DeliveryQueryDto,
    query: true,
    fields: {
      status: querySlot(["pending", "delivered", "failed", "other"]),
      limit: querySlot(["1", "100", "101"]),
      offset: querySlot(["0", "5", "-1"]),
    },
  },
  roster: {
    cls: integrations.RosterQueryDto,
    query: true,
    fields: {
      limit: querySlot(["1", "1000", "5000"]),
      offset: querySlot(["0", "5"]),
      filter: (r) =>
        r.pick(["", "status='active'", x(300), x(301), "dateLastModified>'2020-01-01T00:00:00Z'"]),
    },
  },
  flow: {
    cls: workflows.FlowBody,
    query: false,
    fields: {
      name: text(159, 160, 161),
      description: text(999, 1000, 1001),
      askAmount: bool,
      escalateAfterHours: numbers,
      escalateRole: text(39, 40, 41),
      escalateMemberId: text(79, 80, 81),
      steps: objects,
    },
  },
  simulate: {
    cls: workflows.SimulateBody,
    query: false,
    fields: {
      amount: numbers,
      requesterId: text(79, 80, 81),
      flow: (r) => r.pick([{}, { name: "x" }, null, "x", 5, [], [1], true]),
    },
  },
  start: {
    cls: workflows.StartBody,
    query: false,
    fields: {
      flowId: uuid,
      title: text(239, 240, 241),
      details: text(3999, 4000, 4001),
      amount: numbers,
    },
  },
  decision: {
    cls: workflows.DecisionBody,
    query: false,
    fields: { decision: choice("approve", "reject"), note: text(999, 1000, 1001), step: numbers },
  },
  note: { cls: workflows.NoteBody, query: false, fields: { note: text(999, 1000, 1001) } },
  reassign: {
    cls: workflows.ReassignBody,
    query: false,
    fields: { memberId: text(79, 80, 81), note: text(999, 1000, 1001) },
  },
  cases: {
    cls: workflows.CaseQueryDto,
    query: true,
    fields: {
      state: querySlot(["pending", "approved", "rejected", "cancelled", "other"]),
      stalled: querySlot(["1", "0"]),
      flowId: (r) => r.pick(["", UUID, "nope"]),
      q: (r) => r.pick(["", " ", "  x ", x(80), x(81), "Laptop"]),
      limit: querySlot(["1", "200", "201"]),
      offset: querySlot(["0", "3", "-2"]),
    },
  },
  queue: {
    cls: workflows.QueueQueryDto,
    query: true,
    fields: { scope: querySlot(["waiting", "mine", "all"]) },
  },
  import: {
    cls: ImportRowsBody,
    query: false,
    fields: {
      rows: (r) =>
        r.pick([
          [],
          [{}],
          [{ name: "a" }, { name: "b" }],
          "x",
          5,
          null,
          {},
          Array.from({ length: 10_000 }, () => ({})),
          Array.from({ length: 10_001 }, () => ({})),
        ]),
      dryRun: bool,
      repeat: bool,
    },
  },
  students: {
    cls: StudentImportBody,
    query: false,
    fields: {
      rows: (r) =>
        r.pick([[], [{}], [{ name: "a" }], "x", null, Array.from({ length: 10_001 }, () => ({}))]),
      dryRun: bool,
      repeat: bool,
      createMissingClasses: bool,
    },
  },
};

const wholeBodies: unknown[] = [null, undefined, [], [1], "x", 5, true];

await writeFixtureAsync(
  "platform_dto",
  "legacy/src/{integrations,workflows,shared}/dto",
  (r) => {
    const name = r.pick(Object.keys(DTOS));
    const dto = DTOS[name] as Dto;
    if (!dto.query && r.chance(0.04)) return { dto: name, body: r.pick(wholeBodies) };
    const body: Record<string, unknown> = {};
    for (const [key, make] of Object.entries(dto.fields)) {
      if (r.chance(0.6)) {
        const value = dto.query ? make(r) : make(r);
        body[key] = dto.query && typeof value !== "string" ? String(value ?? "") : value;
      }
    }
    if (r.chance(0.1)) body.unknown = "x";
    return { dto: name, body };
  },
  async (input) => {
    const dto = DTOS[input.dto] as Dto;
    try {
      const value = await pipe.transform(input.body, {
        type: dto.query ? "query" : "body",
        metatype: dto.cls,
      });
      return { ok: JSON.parse(JSON.stringify(value ?? null)) as unknown };
    } catch (e) {
      return { err: (e as Error).message };
    }
  },
  2400,
);
