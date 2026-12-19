import { SYNTHETIC_ENV } from "../legacy/test/support/synthetic-env.ts";
import { writeFixture } from "../lib/emit.ts";
import type { Rng } from "../lib/prng.ts";

Object.assign(process.env, SYNTHETIC_ENV);
const { settleEntry, readRange } = await import("../legacy/src/calendar/entry-rules.ts");

const LEGACY = "legacy/src/calendar/entry-rules.ts";
const TYPES = ["holiday", "exam", "event", "vacation", "meeting", "closure"];
const DAYS = [
  "2026-01-10",
  "2026-01-11",
  "2026-02-29",
  "2024-02-29",
  "1999-12-31",
  "2000-01-01",
  "2100-12-31",
  "2101-01-01",
  "2026-13-01",
  "x",
  "",
  "2026-06-15",
  "2026-06-16",
  "2026-12-31",
  "2027-01-01",
];
const TIMES = ["08:00", "09:30", "09:30", "17:45", "00:00", "23:59"];
const TITLES = ["Sports day", "  Padded  ", "", "   ", "A".repeat(90), "\u00a0x\u00a0", "Ünï"];

const maybe = <T>(r: Rng, p: number, f: () => T): T | undefined => (r.chance(p) ? f() : undefined);
const time = (r: Rng): string | null | undefined => {
  const roll = r.int(0, 9);
  if (roll < 5) return undefined;
  if (roll < 7) return null;
  return r.pick(TIMES);
};

writeFixture(
  "calendar_settle_entry",
  LEGACY,
  (r) => {
    const current = r.chance(0.5)
      ? {
          title: r.pick(["Open day", "Term start"]),
          type: r.pick(TYPES),
          startDate: r.pick(["2026-01-10", "2026-06-15"]),
          endDate: r.pick(["2026-01-10", "2026-01-12", "2026-06-15"]),
          startTime: r.pick([null, "09:00", "10:00"]),
          endTime: r.pick([null, "11:00", "10:30"]),
          location: r.pick(["", "Hall"]),
          audience: r.pick(["everyone", "staff"]),
          description: r.pick(["", "Bring a pen"]),
        }
      : null;
    const input: Record<string, unknown> = {};
    const put = (k: string, v: unknown) => {
      if (v !== undefined) input[k] = v;
    };
    put(
      "title",
      maybe(r, 0.6, () => r.pick(TITLES)),
    );
    put(
      "type",
      maybe(r, 0.5, () => r.pick(TYPES)),
    );
    put(
      "startDate",
      maybe(r, 0.6, () => r.pick(DAYS)),
    );
    put(
      "endDate",
      maybe(r, 0.5, () => r.pick(DAYS)),
    );
    put("startTime", time(r));
    put("endTime", time(r));
    put(
      "location",
      maybe(r, 0.3, () => r.pick(["", "Gym"])),
    );
    put(
      "audience",
      maybe(r, 0.4, () => r.pick(["everyone", "staff"])),
    );
    put(
      "description",
      maybe(r, 0.3, () => r.pick(["", "Notes"])),
    );
    return { current, input };
  },
  (i) => {
    try {
      return { ok: settleEntry(i.current as never, i.input as never) };
    } catch (e) {
      return { err: (e as Error).message };
    }
  },
  600,
);

writeFixture(
  "calendar_read_range",
  LEGACY,
  (r) => ({ from: r.pick(DAYS), to: r.pick(DAYS) }),
  (i) => {
    try {
      return { ok: readRange(i.from, i.to) };
    } catch (e) {
      return { err: (e as Error).message };
    }
  },
);
