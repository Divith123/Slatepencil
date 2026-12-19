// Run with parity/legacy as the working directory (`cd parity/legacy && tsx ../gen/records-fields.ts`):
// the legacy modules it loads are decorated.
//
// What a note, a task and a meeting may hold, and when a meeting counts as still to come, run
// through the real legacy functions (`records/fields.ts`, `records/meetings.service.ts`,
// `notices/body.ts`).
import { SYNTHETIC_ENV } from "../legacy/test/support/synthetic-env.ts";
import { writeFixture } from "../lib/emit.ts";
import type { Rng } from "../lib/prng.ts";

Object.assign(process.env, SYNTHETIC_ENV);
const { readNote, readTask, readMeeting } = await import("../legacy/src/records/fields.ts");
const { phaseOf } = await import("../legacy/src/records/meetings.service.ts");
const { cleanBody } = await import("../legacy/src/notices/body.ts");

const SPACES = [
  " ",
  "  ",
  "\t",
  "\n",
  "\r\n",
  "\r",
  "\u00a0",
  "\u2028",
  "\u2029",
  "\u0085",
  "\ufeff",
  "",
  "\n\n\n",
  "\n\n\n\n\n",
];
const WORDS = ["Parent call", "Fee", "x", "ü", "日本", "😀", "{a}", "line", "- item", "Done."];

function text(r: Rng, long = false): string {
  const parts: string[] = [];
  for (let n = r.int(0, long ? 12 : 4); n > 0; n--) parts.push(r.pick(WORDS), r.pick(SPACES));
  const base = parts.join("");
  return r.chance(0.08) ? base.repeat(r.pick([40, 200, 1200])) : base;
}

const DAYS = [
  "2026-03-15",
  "2026-02-30",
  "2026-3-5",
  "1999-12-31",
  "2101-01-01",
  "2026-03-15T10:00",
  "",
  "soon",
  "2000-01-01",
  "2100-12-31",
];
const TIMES = [
  "10:30",
  "9:05",
  " 09:05 ",
  "24:00",
  "12:60",
  "7:5",
  "",
  "ten",
  "00:00",
  "23:59",
  "1:00 PM",
  "009:00",
];

const whole = (value: unknown): boolean =>
  typeof value === "string"
    ? value.isWellFormed()
    : Array.isArray(value)
      ? value.every(whole)
      : value !== null && typeof value === "object"
        ? Object.values(value).every(whole)
        : true;

/** Draws again until the legacy's answer holds no half of a character (a fixture cannot). */
function wellFormed<I>(r: Rng, draw: (r: Rng) => I, answer: (input: I) => unknown): I {
  for (let attempt = 0; attempt < 200; attempt++) {
    const input = draw(r);
    if (whole(answer(input))) return input;
  }
  return draw(r);
}

function odd(r: Rng): unknown {
  return r.pick([null, 5, 0, true, false, {}, [], ["a"]]);
}

function field(r: Rng, make: (r: Rng) => unknown): unknown {
  return r.chance(0.12) ? odd(r) : make(r);
}

function noteBody(r: Rng): Record<string, unknown> {
  return {
    ...(r.chance(0.7) ? { title: field(r, (x) => text(x)) } : {}),
    ...(r.chance(0.7) ? { body: field(r, (x) => text(x, true)) } : {}),
  };
}

const noteAnswer = (i: { body: unknown; current: { title: string; body: string } | null }) => {
  try {
    return { ok: readNote(i.body as never, i.current ?? undefined) };
  } catch (e) {
    return { err: (e as Error).message };
  }
};

writeFixture(
  "records_note",
  "legacy/src/records/fields.ts",
  (r0) =>
    wellFormed(
      r0,
      (r) => ({
        body: noteBody(r),
        current: r.chance(0.5) ? { title: text(r), body: text(r) } : null,
      }),
      noteAnswer,
    ),
  noteAnswer,
  600,
);

const taskAnswer = (i: { body: unknown; creating: boolean }) => {
  try {
    return { ok: readTask(i.body as never, i.creating) };
  } catch (e) {
    return { err: (e as Error).message };
  }
};

writeFixture(
  "records_task",
  "legacy/src/records/fields.ts",
  (r0) =>
    wellFormed(
      r0,
      (r) => ({
        creating: r.chance(0.4),
        body: {
          ...(r.chance(0.7) ? { title: field(r, (x) => text(x)) } : {}),
          ...(r.chance(0.5) ? { body: field(r, (x) => text(x, true)) } : {}),
          ...(r.chance(0.5)
            ? { status: field(r, (x) => x.pick(["todo", "in-progress", "done", "Done", "", "x"])) }
            : {}),
          ...(r.chance(0.5) ? { dueOn: field(r, (x) => x.pick([...DAYS, null])) } : {}),
          ...(r.chance(0.5)
            ? { assigneeId: field(r, (x) => x.pick(["m-1", "", null, "x".repeat(70)])) }
            : {}),
        },
      }),
      taskAnswer,
    ),
  taskAnswer,
  800,
);

writeFixture(
  "records_meeting",
  "legacy/src/records/fields.ts",
  (r) => ({
    creating: r.chance(0.4),
    current: r.chance(0.5)
      ? {
          startTime: r.pick(["09:00", "10:30", "00:00"]),
          endTime: r.pick(["09:30", "10:30", "23:59"]),
        }
      : null,
    body: {
      ...(r.chance(0.7) ? { title: field(r, (x) => text(x)) } : {}),
      ...(r.chance(0.7) ? { heldOn: field(r, (x) => x.pick(DAYS)) } : {}),
      ...(r.chance(0.7) ? { startTime: field(r, (x) => x.pick(TIMES)) } : {}),
      ...(r.chance(0.7) ? { endTime: field(r, (x) => x.pick(TIMES)) } : {}),
      ...(r.chance(0.4) ? { location: field(r, (x) => text(x)) } : {}),
      ...(r.chance(0.4) ? { notes: field(r, (x) => text(x, true)) } : {}),
      ...(r.chance(0.4)
        ? { status: field(r, (x) => x.pick(["scheduled", "completed", "cancelled", "held", ""])) }
        : {}),
      ...(r.chance(0.4)
        ? {
            attendees: r.chance(0.15)
              ? odd(r)
              : Array.from({ length: r.pick([0, 1, 3, 20, 21]) }, () =>
                  r.chance(0.2)
                    ? odd(r)
                    : {
                        ...(r.chance(0.8) ? { name: text(r) } : {}),
                        ...(r.chance(0.5) ? { role: text(r) } : {}),
                      },
                ),
          }
        : {}),
    },
  }),
  (i) => {
    try {
      return { ok: readMeeting(i.body as never, i.creating, i.current ?? undefined) };
    } catch (e) {
      return { err: (e as Error).message };
    }
  },
  900,
);

writeFixture(
  "records_phase",
  "legacy/src/records/meetings.service.ts",
  (r) => ({
    meeting: {
      heldOn: r.pick(["2026-03-14", "2026-03-15", "2026-03-16"]),
      endTime: r.pick(["09:00", "10:30", "10:31", "23:59"]),
      status: r.pick(["scheduled", "scheduled", "completed", "cancelled"]),
    },
    now: { day: "2026-03-15", time: r.pick(["00:00", "10:29", "10:30", "10:31", "23:59"]) },
  }),
  (i) => ({ phase: phaseOf(i.meeting as never, i.now) }),
  300,
);

writeFixture(
  "records_clean_body",
  "legacy/src/notices/body.ts",
  (r0) =>
    wellFormed(
      r0,
      (r) => ({
        input: field(r, (x) => text(x, true)),
        max: r.pick([5, 50, 160, 4000, 10_000, 50_000]),
      }),
      (i) => ({ out: cleanBody(i.input, i.max) }),
    ),
  (i) => ({ out: cleanBody(i.input, i.max) }),
  600,
);
