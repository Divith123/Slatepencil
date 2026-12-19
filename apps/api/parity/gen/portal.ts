// Run with `tsx parity/gen/portal.ts`: the legacy rules of the parent portal, run on seeded inputs.
import { SYNTHETIC_ENV } from "../legacy/test/support/synthetic-env.ts";
import { writeFixture } from "../lib/emit.ts";
import type { Rng } from "../lib/prng.ts";

Object.assign(process.env, SYNTHETIC_ENV);
const { monthBounds, parseMonth } = await import("../legacy/src/portal/months.ts");
const { inviteBlock, portalStatus } = await import("../legacy/src/portal/portal-invite.ts");

const month = (r: Rng): unknown => {
  if (r.chance(0.1)) return r.pick([null, 5, undefined, true, [], {}]);
  const year = r.chance(0.75)
    ? r.pick([2000, 2001, 2024, 2026, 2099, 2100])
    : r.pick([1999, 2101, 0, 9999]);
  const m = r.chance(0.8) ? r.pick([1, 2, 6, 9, 10, 12]) : r.pick([0, 13, 99]);
  const text = `${String(year).padStart(4, "0")}-${String(m).padStart(2, "0")}`;
  return r.chance(0.7)
    ? text
    : r.pick([
        `${text}-01`,
        ` ${text}`,
        `${text}\n`,
        text.replace("-", "/"),
        text.slice(0, 6),
        "２０２６-１０",
      ]);
};

writeFixture(
  "portal_month",
  "legacy/src/portal/months.ts",
  (r) => ({ raw: month(r) }),
  (i) => {
    const parsed = parseMonth(i.raw);
    return { month: parsed ?? null, bounds: parsed === undefined ? null : monthBounds(parsed) };
  },
  400,
);

writeFixture(
  "portal_status",
  "legacy/src/portal/portal-invite.ts",
  (r) => ({
    hasAccess: r.chance(0.3),
    expiresMs: r.chance(0.4) ? null : r.pick([99, 100, 101, 5000, 0]),
    nowMs: 100,
  }),
  (i) => ({
    status: portalStatus(
      {
        hasAccess: i.hasAccess,
        invitation: i.expiresMs === null ? undefined : { expiresAt: new Date(i.expiresMs) },
      },
      new Date(i.nowMs),
    ),
  }),
);

writeFixture(
  "portal_invite_block",
  "legacy/src/portal/portal-invite.ts",
  (r) => ({
    email: r.chance(0.2) ? "" : "a@example.test",
    membership: r.pick([undefined, "guardian", "teacher", "admin"]),
    invitation: r.pick([undefined, "guardian", "teacher", "admin"]),
  }),
  (i) => ({
    reason:
      inviteBlock({
        email: i.email,
        membership: i.membership === undefined ? undefined : { role: i.membership },
        invitation: i.invitation === undefined ? undefined : { role: i.invitation },
      }) ?? null,
  }),
);
