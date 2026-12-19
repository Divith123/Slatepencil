// The ID-card rules (not the QR code, which parity/gen/campus.ts covers), run by the real legacy
// functions in packages/shared/src/cards.
import {
  DENIAL_REASONS,
  decideAccess,
  denialMessage,
} from "../../../web/src/lib/domain/cards/access.ts";
import {
  REVOKE_REASONS,
  addMonths,
  cardLabel,
  cardState,
  lastDayOfCard,
  validityProblem,
} from "../../../web/src/lib/domain/cards/credential.ts";
import { ZONE_DEFAULTS, givenTo } from "../../../web/src/lib/domain/cards/shapes.ts";
import { writeFixture } from "../lib/emit.ts";
import type { Rng } from "../lib/prng.ts";

const pad = (n: number, w = 2) => String(n).padStart(w, "0");
const leap = (y: number) => (y % 4 === 0 && y % 100 !== 0) || y % 400 === 0;
const lastOf = (y: number, m: number) =>
  m === 2 ? (leap(y) ? 29 : 28) : [4, 6, 9, 11].includes(m) ? 30 : 31;
const realDay = (r: Rng): string => {
  const year = r.pick([
    0, 4, 50, 99, 100, 1900, 2000, 2024, 2026, 2026, 2026, 2027, 2028, 2100, 9998, 9999,
  ]);
  const month = r.int(1, 12);
  const date = Math.min(lastOf(year, month), r.pick([1, 28, 29, 30, 31, r.int(1, 28)]));
  return `${pad(year, 4)}-${pad(month)}-${pad(date)}`;
};
const attempt = <T>(f: () => T): T | null => {
  try {
    return f();
  } catch {
    return null;
  }
};

writeFixture(
  "cards_label",
  "packages/shared/src/cards/credential.ts",
  (r) => ({ number: r.pick([0, 1, 9, 42, 999_999, 1_000_000, 1_234_567, r.int(1, 2_000_000)]) }),
  (i) => cardLabel(i.number),
);

writeFixture(
  "cards_add_months",
  "packages/shared/src/cards/credential.ts",
  (r) => ({
    day: realDay(r),
    months: r.pick([0, 1, 1, 2, 11, 12, 12, 13, 24, 36, 59, 60, r.int(0, 70)]),
  }),
  // Past year 9999 the legacy writes a five-digit year; the Rust answers null (see `# Differs`).
  (i) => {
    const text = attempt(() => addMonths(i.day, i.months));
    return text !== null && text.length === 10 ? text : null;
  },
);

writeFixture(
  "cards_last_day_of_card",
  "packages/shared/src/cards/credential.ts",
  (r) => ({ from: realDay(r), months: r.pick([1, 1, 3, 12, 12, 24, 60, r.int(1, 60)]) }),
  (i) => attempt(() => lastDayOfCard(i.from, i.months)),
);

writeFixture(
  "cards_validity_problem",
  "packages/shared/src/cards/credential.ts",
  (r) => ({
    from: r.chance(0.8) ? realDay(r) : r.pick(["2026-02-30", "2026-13-01", "", "x", "2026-1-01"]),
    months: r.pick([-1, 0, 1, 12, 60, 61, 100]),
  }),
  (i) => validityProblem(i.from, i.months),
);

const DAYS = ["2026-10-31", "2026-11-01", "2026-11-15", "2026-11-30", "2026-12-01"];
writeFixture(
  "cards_card_state",
  "packages/shared/src/cards/credential.ts",
  (r) => ({
    status: r.pick(["active", "active", "revoked"] as const),
    validFrom: r.pick(["2026-11-01", "2026-11-15"]),
    validUntil: r.pick(["2026-11-15", "2026-11-30"]),
    today: r.pick(DAYS),
  }),
  (i) => cardState(i, i.today),
);

const clock = (r: Rng) => r.pick(["00:00", "08:00", "09:00", "12:30", "15:00", "23:59"]);
writeFixture(
  "cards_decide_access",
  "packages/shared/src/cards/access.ts",
  (r) => {
    const present = r.chance(0.9);
    return {
      card: present
        ? {
            status: r.pick(["active", "active", "active", "active", "active", "revoked"] as const),
            revokedReason: r.pick([null, ...REVOKE_REASONS]),
            validFrom: r.pick([
              "2026-01-01",
              "2026-01-01",
              "2026-01-01",
              "2026-11-06",
              "2026-11-07",
            ]),
            validUntil: r.pick([
              "2026-11-05",
              "2026-11-06",
              "2026-12-31",
              "2026-12-31",
              "2026-12-31",
            ]),
            holderActive: r.chance(0.92),
          }
        : null,
      zoneOpen: r.pick([true, true, true, true, true, false, null]),
      window: r.chance(0.1)
        ? null
        : {
            validFrom: r.chance(0.8) ? null : r.pick(["2026-11-01", "2026-11-07"]),
            validUntil: r.chance(0.8) ? null : r.pick(["2026-11-05", "2026-11-30"]),
            weekdays: r.chance(0.7) ? null : r.int(1, 127),
            fromTime: r.chance(0.7) ? null : clock(r),
            untilTime: r.chance(0.7) ? null : clock(r),
          },
      now: {
        day: r.pick(["2026-11-05", "2026-11-06", "2026-11-06", "2026-11-07", "2026-11-09"]),
        time: clock(r),
      },
    };
  },
  (i) => decideAccess(i.card, i.zoneOpen, i.window, i.now),
);

writeFixture(
  "cards_denial_message",
  "packages/shared/src/cards/access.ts",
  (r) => ({ reason: r.pick(DENIAL_REASONS), revoked: r.pick([null, ...REVOKE_REASONS]) }),
  (i) => denialMessage(i.reason, i.revoked),
);

writeFixture(
  "cards_given_to",
  "packages/shared/src/cards/shapes.ts",
  (r) => ({ zone: r.pick(ZONE_DEFAULTS), holder: r.pick(["student", "staff"] as const) }),
  (i) => givenTo(i.zone, i.holder),
);
