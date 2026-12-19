// Run with parity/legacy as the working directory (`cd parity/legacy && tsx ../gen/records-dto.ts`):
// the legacy request classes are decorated, and tsx reads the decorator settings from the working
// directory's tsconfig.
import { SYNTHETIC_ENV } from "../legacy/test/support/synthetic-env.ts";
import { writeFixtureAsync } from "../lib/emit.ts";
import type { Rng } from "../lib/prng.ts";

Object.assign(process.env, SYNTHETIC_ENV);
const { requestValidation } = await import("../legacy/src/shared/pipes/validation.pipe.ts");
const { NoteBody, TaskBody, MeetingBody, TimelineQueryDto, FileNameQueryDto } =
  await import("../legacy/src/records/dto/records.dto.ts");

const pipe = requestValidation();
const BODIES = { note: NoteBody, task: TaskBody, meeting: MeetingBody } as const;
const QUERIES = { timeline: TimelineQueryDto, file: FileNameQueryDto } as const;
type Dto = keyof typeof BODIES | keyof typeof QUERIES;

const texts = (r: Rng): string =>
  r.pick([
    "",
    " ",
    "  Parent call  ",
    "Fee reminder",
    "line one\nline two",
    "x".repeat(10),
    "x".repeat(11),
    "x".repeat(40),
    "x".repeat(41),
    "x".repeat(64),
    "x".repeat(65),
    "x".repeat(80),
    "x".repeat(81),
    "x".repeat(120),
    "x".repeat(121),
    "x".repeat(255),
    "x".repeat(256),
    "x".repeat(50_000),
    "x".repeat(50_001),
    "😀".repeat(60),
    "todo",
    "in-progress",
    "done",
    "2026-02-30",
    "2026-03-15",
    "10:30",
    "9:05",
    "25:00",
    "scheduled",
    "completed",
  ]);
const odd = (r: Rng): unknown => r.pick([null, 5, 0, -1, 3.5, true, false, {}, [], ["a"], [1]]);
const attendee = (r: Rng): unknown =>
  r.chance(0.6)
    ? {
        ...(r.chance(0.8) ? { name: texts(r) } : {}),
        ...(r.chance(0.6) ? { role: texts(r) } : {}),
      }
    : r.pick([null, 5, "x", [], [1], true]);
const attendees = (r: Rng): unknown =>
  r.chance(0.2)
    ? odd(r)
    : Array.from({ length: r.pick([0, 1, 2, 3, 20, 21, 25]) }, () => attendee(r));
const limit = (r: Rng): string =>
  r.pick(["", "0", "1", "30", "100", "101", "200", "201", "-1", "2.5", "abc", "1e2", " 7 "]);

const OF: Record<Dto, readonly string[]> = {
  note: ["title", "body", "unknown"],
  task: ["title", "body", "status", "dueOn", "assigneeId", "unknown"],
  meeting: [
    "title",
    "heldOn",
    "startTime",
    "endTime",
    "location",
    "notes",
    "status",
    "attendees",
    "unknown",
  ],
  timeline: ["limit", "before", "unknown"],
  file: ["name", "unknown"],
};

const wholeBodies: unknown[] = [null, undefined, [], [1], "x", 5, true];

await writeFixtureAsync(
  "records_dto",
  "legacy/src/records/dto/records.dto.ts",
  (r) => {
    const dto = r.pick(Object.keys(OF) as Dto[]);
    const isQuery = dto in QUERIES;
    if (!isQuery && r.chance(0.04)) return { dto, body: r.pick(wholeBodies) };
    const body: Record<string, unknown> = {};
    for (const key of OF[dto]) {
      if (!r.chance(0.6)) continue;
      if (isQuery) body[key] = key === "limit" ? limit(r) : texts(r);
      else if (key === "attendees") body[key] = attendees(r);
      else body[key] = r.chance(0.15) ? odd(r) : texts(r);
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
  900,
);
