// The requests rules against the real legacy functions: the types and their service times, the
// states, who decides and who reads which request, and the days of a leave.
import { SYNTHETIC_ENV } from "../legacy/test/support/synthetic-env.ts";
import { writeFixture } from "../lib/emit.ts";

Object.assign(process.env, SYNTHETIC_ENV);
const orm = "../legacy/node_modules/drizzle-orm";
const { PgDialect } = await import(`${orm}/pg-core/index.js`);
const shared = await import("../../../web/src/lib/domain/requests/index.ts");
const routing = await import("../legacy/src/requests/request-routing.ts");
const calendar = await import("../legacy/src/shared/utils/calendar.ts");

const {
  REQUEST_TYPES,
  REQUEST_TYPE_IDS,
  STATUS_LABELS,
  isOpen,
  isOverdue,
  requestLabel,
  serviceDaysOf,
} = shared;
const dialect = new PgDialect();

const STATUSES = Object.keys(STATUS_LABELS);
writeFixture(
  "requests_types",
  "packages/shared/src/requests/requests.ts",
  (r) => ({
    type: r.pick(REQUEST_TYPE_IDS),
    priority: r.pick(["normal", "urgent"]),
    status: r.pick(STATUSES),
    due: r.pick(["2026-11-01", "2026-11-06", "2026-11-09"]),
    today: r.pick(["2026-11-01", "2026-11-06", "2026-11-09"]),
    number: r.pick([0, 1, 7, 42, 999, 1000, 9999, 10000, 12345, 123456]),
  }),
  (i) => ({
    info: REQUEST_TYPES[i.type as keyof typeof REQUEST_TYPES],
    days: serviceDaysOf(i.type as never, i.priority as never),
    open: isOpen(i.status as never),
    overdue: isOverdue({ status: i.status as never, dueOn: i.due }, i.today),
    label: requestLabel(i.number),
    statusLabel: STATUS_LABELS[i.status as keyof typeof STATUS_LABELS],
  }),
);

const ROLES = [
  "owner",
  "admin",
  "teacher",
  "accountant",
  "front-desk",
  "gate",
  "canteen",
  "staff",
  "guardian",
  "nonsense",
];
const UUID = "3f2c1a9e-0000-4000-8000-000000000001";
writeFixture(
  "requests_routing",
  "legacy/src/requests/request-routing.ts",
  (r) => ({
    role: r.pick(ROLES),
    type: r.pick(REQUEST_TYPE_IDS),
    status: r.pick(STATUSES),
    memberId: r.pick(["m1", "m2", UUID]),
    assigneeId: r.pick([null, "m1", "m2"]),
    raisedBy: r.pick([null, "m1", "m2"]),
  }),
  (i) => {
    const access = { role: i.role, memberId: i.memberId, workspaceId: "w1" } as never;
    const visible = dialect.sqlToQuery(routing.visibleTo(access));
    const waiting = dialect.sqlToQuery(routing.waitingOn(access));
    const types: string[] = visible.params.slice(1, visible.params.length - 2) as string[];
    const decidedParams = waiting.params.slice(0, waiting.params.length - 3) as string[];
    return {
      decides: routing.decides(i.role, i.type as never),
      oversees: routing.oversees(i.role),
      decided: routing.typesDecidedBy(i.role),
      readable: types.length > 0 && visible.sql.includes(" in (") ? types : [],
      waitingTypes: waiting.sql.includes('"type" in (') ? decidedParams : [],
      escalatedToo: waiting.sql.includes('"escalated_at" is not null'),
      can: routing.abilitiesOf(access, {
        type: i.type as never,
        status: i.status,
        assigneeId: i.assigneeId,
        raisedByMemberId: i.raisedBy,
      }),
    };
  },
  400,
);

const WEEKS = [
  [],
  ["mon", "tue", "wed", "thu", "fri"],
  ["mon", "tue", "wed", "thu", "fri", "sat"],
  ["sat", "sun"],
  ["mon"],
];
const DAYS = [
  "2026-11-14",
  "2026-11-15",
  "2026-11-16",
  "2026-11-07",
  "2026-11-21",
  "2026-11-28",
  "nonsense",
  "2026-11-1",
  "2024-02-29",
  "2026-11-22",
  "2000-01-01",
  "1999-12-31",
  "2100-12-31",
  "2101-01-01",
  "2026-13-01",
  "",
  "2026-11-06T00:00",
];
writeFixture(
  "requests_leave",
  "legacy/src/shared/utils/calendar.ts",
  (r) => ({
    day: r.pick(DAYS),
    week: r.pick(WEEKS),
    saturdayOff: r.pick(["none", "second", "first-third", "second-fourth", "nonsense"]),
  }),
  (i) => ({
    working: calendar.isWorkingDay(i.day, {
      workingWeek: i.week as never,
      saturdayOff: i.saturdayOff,
    }),
    parsed: calendar.parseIsoDate(i.day) ?? null,
  }),
  400,
);
