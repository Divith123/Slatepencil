// The rules behind the integrations and workflows modules, run on seeded input: whether a key or a
// webhook may be saved, how a flow is judged, which route a request takes, who may decide a step,
// and where a request would go.
import { readFilter } from "../legacy/src/integrations/roster/roster-filter.ts";
import { simulateFlow } from "../legacy/src/workflows/simulate.ts";
import {
  clientProblems,
  successRate,
  webhookProblems,
} from "../../../web/src/lib/domain/integrations/index.ts";
import {
  caseProblems,
  flowProblems,
  mayDecideStep,
  routeFor,
} from "../../../web/src/lib/domain/workflows/index.ts";
import { writeFixture } from "../lib/emit.ts";
import type { Rng } from "../lib/prng.ts";

const x = (n: number) => "x".repeat(n);
const TODAY = "2026-11-06";

const names =
  (...sizes: number[]) =>
  (r: Rng): string =>
    r.chance(0.3)
      ? r.pick(["", " ", "  ", "\u00a0"])
      : r.chance(0.35)
        ? x(r.pick(sizes))
        : r.pick(["Library sync", " CRM ", "😀".repeat(40), "Admin"]);

// --- keys and webhooks -------------------------------------------------------------------------
const SCOPES = ["org.read", "classes.read", "students.read", "guardians.read", "staff.read"];
const EVENTS = [
  "student.created",
  "student.updated",
  "student.deleted",
  "payment.recorded",
  "notice.published",
];
const list =
  (all: string[], bad: string[]) =>
  (r: Rng): string[] => {
    const n = r.pick([0, 1, 1, 2, 3, 5]);
    const out = Array.from({ length: n }, () => (r.chance(0.12) ? r.pick(bad) : r.pick(all)));
    return out;
  };

writeFixture(
  "integrations_client_problems",
  "packages/shared/src/integrations/rules.ts",
  (r) => ({
    name: names(79, 80, 81)(r),
    description: r.chance(0.6) ? "" : x(r.pick([299, 300, 301])),
    scopes: list(SCOPES, ["bogus", "ORG.READ", ""])(r),
    expiresOn: r.pick([
      null,
      null,
      "2026-11-06",
      "2026-11-05",
      "2026-11-07",
      "2028-11-05",
      "2028-11-06",
      "2028-11-07",
      "2026-1-1",
      "abc",
      "",
      "2026-13-45",
      "2027-02-30",
      "9999-12-31",
      "２０２７-01-01",
      "2027-01-01 ",
    ]),
    ownerId: null,
    today: r.pick([TODAY, "2026-12-31", "2028-02-29"]),
  }),
  (i) => clientProblems(i, i.today),
  400,
);

const URLS = [
  "https://example.com/hooks",
  "https://example.com",
  "http://example.com/hooks",
  "HTTPS://Example.COM/x",
  " https://example.com/x ",
  "https://",
  "https:///x",
  "ftp://example.com",
  "example.com",
  "//example.com",
  "https://user:pw@example.com/x",
  "https://example.com/x#frag",
  "https://example.com?q=@",
  "https://example.com/a b",
  "https://exa mple.com",
  "https://[::1]:8443/hook",
  "https://example.com:8443/hook",
  "ht tp://example.com",
  "1http://example.com",
  "h+t.t-p://example.com",
  "https://example.com/\n",
  "",
  " ",
  "https://ü.example/ü",
  "https://example.com/" + x(480),
  "https://example.com/" + x(481),
  "mailto:a@b.c",
  "https://@example.com/",
  "https://example.com/?#",
];
writeFixture(
  "integrations_webhook_problems",
  "packages/shared/src/integrations/rules.ts",
  (r) => ({
    name: names(79, 80, 81)(r),
    url: r.pick(URLS),
    events: list(EVENTS, ["bogus", "student.CREATED", ""])(r),
    ownerId: null,
    allowInsecure: r.chance(0.5),
  }),
  (i) => webhookProblems(i, { allowInsecure: i.allowInsecure }),
  400,
);

writeFixture(
  "integrations_success_rate",
  "packages/shared/src/integrations/integrations.ts",
  (r) => ({
    delivered: r.pick([0, 1, 2, 3, 7, 50, 99, 1000, 123456]),
    failed: r.pick([0, 1, 2, 3, 6, 49, 1000, 654321]),
  }),
  (i) => successRate(i.delivered, i.failed),
);

// --- workflows ---------------------------------------------------------------------------------
const ROLES = ["owner", "admin", "teacher", "accountant", "front-desk", "staff"];
const MEMBERS = ["m1", "m2", "m3", "m4", "m5"];
const subset = (all: string[], r: Rng, max = 3): string[] => {
  const n = r.int(0, max);
  return Array.from({ length: n }, () => r.pick(all));
};
const dedup = (items: string[], r: Rng): string[] => (r.chance(0.9) ? [...new Set(items)] : items);
const stepInput = (r: Rng, index: number, ask: boolean) => ({
  name: names(79, 80, 81)(r),
  roles: dedup(subset(ROLES, r, r.chance(0.05) ? 22 : 2), r),
  memberIds: dedup(subset(MEMBERS, r, 2), r),
  appliesFromAmount:
    index === 0 && r.chance(0.85)
      ? 0
      : ask
        ? r.pick([0, 1000, 5000, 100000, -1, 1.5, Number.NaN, 0])
        : r.pick([0, 0, 0, 5]),
});
const flowInput = (r: Rng) => {
  const ask = r.chance(0.5);
  const hours = r.pick([null, null, 1, 24, 72, 720, 721, 0, -5]);
  const both = r.chance(0.08);
  return {
    name: names(79, 80, 81)(r),
    description: r.chance(0.8) ? "" : x(r.pick([499, 500, 501])),
    askAmount: ask,
    escalateAfterHours: hours,
    escalateRole: hours !== null || both ? r.pick([null, "admin", "owner"]) : null,
    escalateMemberId: both ? "m1" : hours !== null && r.chance(0.3) ? r.pick(MEMBERS) : null,
    steps: Array.from({ length: r.pick([0, 1, 1, 2, 3, 3, 4]) }, (_, n) => stepInput(r, n, ask)),
  };
};
const nan = (flow: ReturnType<typeof flowInput>) => flow;

writeFixture(
  "workflows_flow_problems",
  "packages/shared/src/workflows/rules.ts",
  (r) => nan(flowInput(r)),
  (flow) => flowProblems(flow),
  400,
);

writeFixture(
  "workflows_case_problems",
  "packages/shared/src/workflows/rules.ts",
  (r) => ({
    title: names(119, 120, 121)(r),
    details: r.chance(0.8) ? "" : x(r.pick([1999, 2000, 2001])),
    amount: r.pick([null, null, 1, 5000, 0, -1, 1.5, 100000]),
    askAmount: r.chance(0.5),
  }),
  (i) => caseProblems({ title: i.title, details: i.details, amount: i.amount }, i.askAmount),
  400,
);

const validFlow = (r: Rng) => {
  const flow = flowInput(r);
  flow.steps = flow.steps.map((s, n) => ({
    ...s,
    appliesFromAmount: n === 0 ? 0 : flow.askAmount ? r.pick([0, 1000, 5000]) : 0,
  }));
  return flow;
};
writeFixture(
  "workflows_route_for",
  "packages/shared/src/workflows/rules.ts",
  (r) => ({
    flow: validFlow(r),
    flowId: r.pick(["f1", null]),
    amount: r.pick([null, 0, 999, 1000, 5000, 100000]),
  }),
  (i) => routeFor({ ...i.flow, id: i.flowId }, i.amount),
);

writeFixture(
  "workflows_may_decide",
  "packages/shared/src/workflows/rules.ts",
  (r) => ({
    memberId: r.pick(MEMBERS),
    role: r.pick(ROLES),
    step: { name: "s", roles: subset(ROLES, r, 2), memberIds: subset(MEMBERS, r, 2) },
    escalateRole: r.pick([null, "admin", "teacher"]),
    escalateMemberId: r.pick([null, "m3", "m5"]),
    escalations: r.pick([0, 0, 1, 2]),
    handedTo: subset(MEMBERS, r, 2),
    requesterId: r.pick([null, "m1", "m2", "m3"]),
    earlierApprovers: subset(MEMBERS, r, 2),
  }),
  (i) =>
    mayDecideStep({
      member: { memberId: i.memberId, role: i.role },
      step: i.step,
      route: { escalateRole: i.escalateRole, escalateMemberId: i.escalateMemberId },
      escalations: i.escalations,
      handedTo: i.handedTo,
      requesterId: i.requesterId,
      earlierApprovers: i.earlierApprovers,
    }),
  600,
);

writeFixture(
  "workflows_simulate",
  "legacy/src/workflows/simulate.ts",
  (r) => ({
    team: MEMBERS.filter(() => r.chance(0.8)).map((id) => ({
      id,
      userId: `u${id}`,
      name: `Person ${id}`,
      email: `${id}@x.test`,
      role: r.pick(ROLES),
    })),
    flow: validFlow(r),
    amount: r.pick([null, 0, 999, 1000, 5000, 100000]),
    requesterId: r.pick([null, "m1", "m2", "m3"]),
  }),
  (i) => simulateFlow(i.team, i.flow, i.amount, i.requesterId),
  400,
);

// --- the roster's filter -----------------------------------------------------------------------
const FILTERS = [
  "",
  "  ",
  "status='active'",
  "status!='tobedeleted'",
  "status='other'",
  "dateLastModified>'2020-01-01T00:00:00Z'",
  "dateLastModified>='2020-01-01T00:00:00.123Z'",
  "dateLastModified<'2021-06-30'",
  "dateLastModified <= '2021-06-30T10:00:00+05:30'",
  "dateLastModified>'2020-01-01T00:00:00Z' AND status='active'",
  "status='active' and dateLastModified<'2030-01-01T00:00:00Z'",
  "dateLastModified>'2020-01-01' AND dateLastModified>'2021-01-01'",
  "name='x'",
  "dateLastModified>'not a date'",
  "dateLastModified>'2020-13-45T00:00:00Z'",
  "status='active' AND",
  "dateLastModified>'2020-01-01T00:00:00Z' AND name='x'",
  "dateLastModified>'2020-02-30T00:00:00Z'",
  "dateLastModified>'2020-01-01T24:00:00Z'",
  "dateLastModified>'2020-01'",
  "dateLastModified>'2020'",
  "dateLastModified > '2020-01-01T00:00Z'",
  "STATUS='active'",
  "status = 'active'",
  "dateLastModified>'2020-01-01T00:00:00.1Z'",
  "dateLastModified>'2020-01-01T00:00:00,5Z'",
  "status='active'  AND  status!='active'",
];
writeFixture(
  "roster_filter",
  "legacy/src/integrations/roster/roster-filter.ts",
  (r) => ({ text: r.chance(0.1) ? null : r.pick(FILTERS) }),
  (i) => {
    try {
      const f = readFilter(i.text ?? undefined);
      return { ok: JSON.parse(JSON.stringify(f)) as unknown };
    } catch (e) {
      return { err: (e as Error).message };
    }
  },
  300,
);
