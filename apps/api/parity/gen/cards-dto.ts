// Run with parity/legacy as the working directory (`cd parity/legacy && tsx ../gen/cards-dto.ts`):
// the legacy request classes are decorated, and tsx reads the decorator settings from the working
// directory's tsconfig.
import { SYNTHETIC_ENV } from "../legacy/test/support/synthetic-env.ts";
import { writeFixtureAsync } from "../lib/emit.ts";
import type { Rng } from "../lib/prng.ts";

Object.assign(process.env, SYNTHETIC_ENV);
const { requestValidation } = await import("../legacy/src/shared/pipes/validation.pipe.ts");
const dtos = await import("../legacy/src/cards/dto/cards.dto.ts");

const pipe = requestValidation();
const BODIES = {
  issue: dtos.IssueBody,
  withdraw: dtos.WithdrawBody,
  access: dtos.AccessBody,
  print: dtos.PrintBody,
  template: dtos.TemplateBody,
  zone: dtos.ZoneBody,
  verify: dtos.VerifyBody,
} as const;
const QUERIES = {
  holders: dtos.HoldersQueryDto,
  cards: dtos.CardsQueryDto,
  retired: dtos.RetiredQueryDto,
  log: dtos.LogQueryDto,
  scans: dtos.ScansQueryDto,
} as const;
type Dto = keyof typeof BODIES | keyof typeof QUERIES;

const UUID = "3f2c1a9e-0000-4000-8000-000000000001";
const texts = (r: Rng): string =>
  r.pick([
    "",
    " ",
    "  Front gate  ",
    "Library",
    "a\u00a0b",
    "x".repeat(80),
    "x".repeat(81),
    "x".repeat(120),
    "x".repeat(121),
    "x".repeat(200),
    "x".repeat(201),
    "x".repeat(480),
    "x".repeat(481),
    "😀".repeat(80),
    "😀".repeat(81),
    "student",
    "staff",
    "Student",
    "lost",
    "stolen",
    "other",
    "sky",
    "gray",
    "none",
    "everyone",
    "active",
    "revoked",
    "true",
    "false",
    "card.issued",
    `SP1.${UUID}.abcdefghijklmnopqrstuv`,
    UUID,
    UUID.toUpperCase(),
    "not-a-uuid",
  ]);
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
    2,
    7,
    12,
    60,
    61,
    127,
    128,
    "Infinity",
    2 ** 40,
  ]);
const odd = (r: Rng): unknown => r.pick([null, 5, 0, -1, 3.5, true, false, {}, [], ["a"], [1]]);
const pageText = (r: Rng): string =>
  r.pick([
    "",
    " ",
    "0",
    "1",
    "25",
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
const dateText = (r: Rng): unknown =>
  r.chance(0.55)
    ? "2026-11-06"
    : r.chance(0.8)
      ? r.pick([
          "",
          " ",
          "2026-13-01",
          "2026-02-30",
          "26-11-06",
          "2026-1-06",
          "2026-11-06\n",
          " 2026-11-06",
          "abc",
          "2026-11-06T10:00",
        ])
      : odd(r);
const clockText = (r: Rng): unknown =>
  r.chance(0.5)
    ? r.pick(["08:00", "15:30", "23:59", "00:00"])
    : r.chance(0.8)
      ? r.pick(["", " ", "24:00", "9:30", "12:60", "8:00", "08:00:00", "ab:cd"])
      : odd(r);
const uuids = (r: Rng): unknown => (r.chance(0.7) ? UUID : r.chance(0.8) ? texts(r) : odd(r));
const within = (low: number, high: number) => (r: Rng) =>
  r.chance(0.6) ? r.pick([low, high, String(low), ` ${high} `, (low + high) >> 1]) : numbers(r);
const pick = (values: readonly string[]) => (r: Rng) => (r.chance(0.7) ? r.pick(values) : texts(r));
const bool = (r: Rng): unknown => (r.chance(0.7) ? r.chance(0.5) : odd(r));

const uuidList =
  (max: number) =>
  (r: Rng): unknown => {
    const k = r.int(0, 9);
    if (k <= 3) return Array.from({ length: r.int(0, 3) }, () => UUID);
    if (k === 4) return [UUID, "nope"];
    if (k === 5) return r.pick([UUID, "nope"]);
    if (k === 6) return Array.from({ length: max + 1 }, () => UUID);
    if (k === 7) return [UUID, 5];
    if (k === 8) return r.pick([null, "", 5, {}]);
    return Array.from({ length: max }, () => UUID);
  };

const zoneOf = (r: Rng): unknown => {
  const k = r.int(0, 9);
  const base: Record<string, unknown> = { zoneId: r.chance(0.8) ? UUID : uuids(r) };
  if (k <= 3) return base;
  if (k === 4) return { ...base, validFrom: dateText(r), validUntil: dateText(r) };
  if (k === 5) return { ...base, weekdays: within(1, 127)(r) };
  if (k === 6) return { ...base, fromTime: clockText(r), untilTime: clockText(r) };
  if (k === 7) return r.pick([null, 5, "x", true, [], [{ zoneId: UUID }], {}]);
  if (k === 8) return { ...base, validFrom: "", validUntil: "", fromTime: "", untilTime: "" };
  return { ...base, extra: "dropped", validFrom: dateText(r) };
};
const zones = (r: Rng): unknown => {
  const k = r.int(0, 9);
  if (k <= 5) return Array.from({ length: r.int(0, 3) }, () => zoneOf(r));
  if (k === 6) return r.pick([[], "x", null, 5, {}, UUID]);
  if (k === 7) return Array.from({ length: 41 }, () => ({ zoneId: UUID }));
  if (k === 8) return Array.from({ length: 40 }, () => ({ zoneId: UUID }));
  return [{ zoneId: UUID }, zoneOf(r)];
};

const FIELDS: Record<string, (r: Rng) => unknown> = {
  holderKind: pick(["student", "staff"]),
  holderId: uuids,
  templateId: uuids,
  validFrom: dateText,
  zoneIds: uuidList(40),
  reason: pick(["lost", "stolen", "damaged", "left", "replaced", "other"]),
  note: texts,
  zones,
  ids: uuidList(24),
  name: (r) => (r.chance(0.5) ? r.pick(["Staff card", "  Front gate  "]) : texts(r)),
  holder: pick(["student", "staff"]),
  validMonths: within(1, 60),
  footer: texts,
  accent: pick(["sky", "green", "amber", "orange", "pink", "purple", "gray"]),
  defaultFor: pick(["none", "students", "staff", "everyone"]),
  open: bool,
  code: texts,
  zoneId: uuids,
  day: dateText,
  granted: pick(["true", "false"]),
  state: pick(["active", "upcoming", "expired", "revoked"]),
  retired: pick(["true", "false"]),
  kind: pick([
    "card.issued",
    "card.replaced",
    "card.revoked",
    "card.access",
    "card.printed",
    "template.saved",
    "template.retired",
    "zone.saved",
    "zone.retired",
  ]),
  q: texts,
  unknown: texts,
};
const PAGE = ["limit", "offset"];
const OF: Record<Dto, readonly string[]> = {
  issue: ["holderKind", "holderId", "templateId", "validFrom", "zoneIds", "unknown"],
  withdraw: ["reason", "note", "unknown"],
  access: ["zones", "unknown"],
  print: ["ids", "unknown"],
  template: ["name", "holder", "validMonths", "footer", "accent", "unknown"],
  zone: ["name", "defaultFor", "open", "unknown"],
  verify: ["code", "zoneId", "unknown"],
  holders: ["q", "unknown"],
  cards: ["q", "state", "holder", ...PAGE, "unknown"],
  retired: ["retired", "unknown"],
  log: ["kind", ...PAGE, "unknown"],
  scans: ["day", "granted", "zoneId", ...PAGE, "unknown"],
};
const GOOD: Partial<Record<Dto, Record<string, unknown>>> = {
  issue: { holderKind: "student", holderId: UUID, templateId: UUID },
  withdraw: { reason: "lost" },
  access: { zones: [{ zoneId: UUID }] },
  print: { ids: [UUID] },
  template: { name: "Student card", holder: "student", validMonths: 12, accent: "sky" },
  zone: { name: "Library", defaultFor: "none", open: true },
  verify: { code: `SP1.${UUID}.abcdefghijklmnopqrstuv`, zoneId: UUID },
};

const wholeBodies: unknown[] = [null, undefined, [], [1], "x", 5, true];

await writeFixtureAsync(
  "cards_dto",
  "legacy/src/cards/dto/cards.dto.ts",
  (r) => {
    if (r.chance(0.12)) {
      return { dto: "access" as Dto, body: { zones: zones(r) } };
    }
    const dto = r.pick(Object.keys(OF) as Dto[]);
    const isQuery = dto in QUERIES;
    if (!isQuery && r.chance(0.03)) return { dto, body: r.pick(wholeBodies) };
    const body: Record<string, unknown> = isQuery ? {} : { ...GOOD[dto] };
    const keep = isQuery ? 0.5 : 0.35;
    for (const key of OF[dto]) {
      if (!r.chance(keep)) continue;
      if (isQuery) {
        body[key] =
          key === "limit" || key === "offset"
            ? pageText(r)
            : key === "day"
              ? String(dateText(r))
              : FIELDS[key]
                ? String(FIELDS[key]!(r))
                : texts(r);
      } else {
        const make = FIELDS[key] ?? texts;
        body[key] = r.chance(0.1) ? odd(r) : make(r);
      }
    }
    return { dto, body };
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
