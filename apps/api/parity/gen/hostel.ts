// The hostel's rules, run by the real legacy functions in packages/shared/src/hostel: the nights a
// leave covers, what a night shows for a resident, and what makes a leave fit to save.
import {
  awayOn,
  canCancel,
  canDecide,
  leaveNights,
  leaveProblems,
  needsAttention,
  nightCounts,
  nightState,
  type LeaveStatus,
  type NightState,
} from "../../../web/src/lib/domain/hostel/hostel.ts";
import { writeFixture } from "../lib/emit.ts";
import type { Rng } from "../lib/prng.ts";

const LEGACY = "packages/shared/src/hostel/hostel.ts";
const pad = (n: number, w = 2) => String(n).padStart(w, "0");
const leap = (y: number) => (y % 4 === 0 && y % 100 !== 0) || y % 400 === 0;
const lastOf = (y: number, m: number) =>
  m === 2 ? (leap(y) ? 29 : 28) : [4, 6, 9, 11].includes(m) ? 30 : 31;
const realDay = (r: Rng): string => {
  const year = r.pick([1999, 2000, 2024, 2026, 2026, 2026, 2027, 2028, 2100]);
  const month = r.int(1, 12);
  const date = Math.min(lastOf(year, month), r.pick([1, 28, 29, 30, 31, r.int(1, 28)]));
  return `${pad(year, 4)}-${pad(month)}-${pad(date)}`;
};
const NEARBY = [
  "2026-02-27",
  "2026-02-28",
  "2026-03-01",
  "2026-03-02",
  "2026-11-05",
  "2026-11-06",
  "2026-11-07",
  "2026-11-09",
  "2026-12-31",
  "2027-01-01",
  "2028-02-28",
  "2028-02-29",
  "2028-03-01",
];
const day = (r: Rng): string => (r.chance(0.7) ? r.pick(NEARBY) : realDay(r));
const anyDay = (r: Rng): string =>
  r.chance(0.8)
    ? day(r)
    : r.pick([
        "",
        "2026-02-30",
        "2026-13-01",
        "2026-1-06",
        "x",
        " 2026-11-06",
        "2026-11-06\n",
        "0000-00-00",
      ]);

writeFixture(
  "hostel_leave_nights",
  LEGACY,
  (r) => ({ leavesOn: day(r), returnsOn: day(r) }),
  (i) => leaveNights(i),
  400,
);

writeFixture(
  "hostel_away_on",
  LEGACY,
  (r) => ({ leavesOn: day(r), returnsOn: day(r), night: day(r) }),
  (i) => awayOn(i, i.night),
  400,
);

const MARKS: (string | null)[] = ["present", "absent", null, null];
writeFixture(
  "hostel_night_state",
  LEGACY,
  (r) => ({ mark: r.pick(MARKS), onLeave: r.chance(0.5) }),
  (i) => nightState(i.mark as "present" | "absent" | null, i.onLeave),
);

const STATES: NightState[] = ["present", "absent", "on_leave", "waiting"];
writeFixture(
  "hostel_night_counts",
  LEGACY,
  (r) => ({ states: Array.from({ length: r.pick([0, 1, 2, 5, 12, 40]) }, () => r.pick(STATES)) }),
  (i) => nightCounts(i.states.map((state) => ({ state }))),
);

writeFixture(
  "hostel_needs_attention",
  LEGACY,
  (r) => ({ state: r.pick(STATES) }),
  (i) => needsAttention(i.state),
);

const STATUSES: LeaveStatus[] = ["requested", "approved", "rejected", "cancelled"];
writeFixture(
  "hostel_leave_can",
  LEGACY,
  (r) => ({ status: r.pick(STATUSES) }),
  (i) => ({ decide: canDecide(i.status), cancel: canCancel(i.status) }),
);

/** `days` after a real day, as text. */
const after = (from: string, days: number): string => {
  const moved = new Date(`${from}T00:00:00Z`);
  moved.setUTCDate(moved.getUTCDate() + days);
  return moved.toISOString().slice(0, 10);
};

writeFixture(
  "hostel_leave_problems",
  LEGACY,
  (r) => {
    const leavesOn = anyDay(r);
    const k = r.int(0, 7);
    const real = day(r);
    // The longest leave and the nights on either side of it, from a real day.
    const returnsOn =
      k === 0
        ? leavesOn
        : k === 1
          ? r.pick(NEARBY)
          : k >= 6
            ? after(real, r.pick([1, 2, 89, 90, 91, 92]))
            : r.chance(0.15)
              ? anyDay(r)
              : r.pick(["2026-11-09", "2027-02-02", "2027-06-01", "2026-12-31"]);
    return {
      leavesOn: k >= 6 ? real : leavesOn,
      returnsOn,
      today: r.chance(0.9) ? r.pick(["2026-11-06", "2026-11-07", "2026-02-28"]) : day(r),
    };
  },
  (i) => leaveProblems(i),
  800,
);
