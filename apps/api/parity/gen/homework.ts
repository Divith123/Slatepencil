import { SYNTHETIC_ENV } from "../legacy/test/support/synthetic-env.ts";
import { writeFixture } from "../lib/emit.ts";
import type { Rng } from "../lib/prng.ts";

Object.assign(process.env, SYNTHETIC_ENV);
const shared = await import("../../../web/src/lib/domain/homework/homework.ts");
const { applyMark } = await import("../legacy/src/homework/homework-marks.ts");

const STATES = ["assigned", "submitted", "returned", "excused"];
const DAYS = ["2026-02-01", "2026-02-02", "2026-02-03", "2026-02-10", "2026-02-28"];
const TEXTS = ["", " ", "  ", "late bus", "well done", "\u00a0", "x"];
const AT = "2026-02-03T04:05:06.000Z";

const state = (r: Rng): string => r.pick(STATES);
const day = (r: Rng): string | null => (r.chance(0.2) ? null : r.pick(DAYS));

function mark(r: Rng): Record<string, unknown> {
  const m: Record<string, unknown> = { state: state(r) };
  if (r.chance(0.5)) m.handedOn = r.chance(0.2) ? null : r.chance(0.1) ? "2026-2-1" : r.pick(DAYS);
  if (r.chance(0.5)) m.note = r.pick(TEXTS);
  if (r.chance(0.5)) m.feedback = r.pick(TEXTS);
  return m;
}

writeFixture(
  "homework_rules",
  "packages/shared/src/homework/homework.ts",
  (r) => {
    const op = r.pick(["problems", "apply", "turn", "derived"]);
    if (op === "turn") return { op, from: state(r), to: state(r) };
    if (op === "derived") {
      return {
        op,
        handedOn: day(r),
        due: r.pick(DAYS),
        today: r.pick(DAYS),
        state: state(r),
        progress: {
          students: r.int(0, 30),
          submitted: r.int(0, 10),
          returned: r.int(0, 10),
          late: 0,
          missing: 0,
          excused: r.int(0, 30),
        },
      };
    }
    const current = {
      state: state(r),
      turn: r.int(0, 3),
      handedOn: day(r),
      note: r.pick(TEXTS),
      feedback: r.pick(TEXTS),
      returnedAt: r.chance(0.5) ? "2026-01-15T10:00:00.000Z" : null,
      returnedById: r.chance(0.5) ? "m-old" : null,
      returnedByName: r.pick(["", "Mr Old"]),
    };
    return {
      op,
      from: r.chance(0.7) ? current.state : state(r),
      current,
      mark: mark(r),
      today: r.pick(DAYS),
    };
  },
  (i) => {
    if (i.op === "turn") return { ok: shared.bumpsTurn(i.from as never, i.to as never) };
    if (i.op === "derived") {
      return {
        ok: [
          shared.isLateHandIn(i.handedOn as never, i.due as string),
          shared.isMissingWork(i.state as never, i.due as string, i.today as string),
          shared.completionOf(i.progress as never),
        ],
      };
    }
    const current = i.current as { handedOn: string | null; note: string; feedback: string };
    if (i.op === "problems") {
      return {
        ok: shared.homeworkMarkProblems(
          i.from as never,
          i.mark as never,
          { handedOn: current.handedOn, note: current.note, feedback: current.feedback },
          i.today as string,
        ),
      };
    }
    const patch = applyMark(i.from as never, i.current as never, i.mark as never, {
      memberId: "m-new",
      name: "Ms New",
      at: new Date(AT),
    });
    return { ok: JSON.parse(JSON.stringify(patch)) };
  },
);
