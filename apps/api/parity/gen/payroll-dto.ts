// Run with parity/legacy as the working directory (`pnpm --filter api run parity:gen` does): the legacy request classes
// are decorated, and tsx reads the decorator settings from the working directory's tsconfig.
import { SYNTHETIC_ENV } from "../legacy/test/support/synthetic-env.ts";
import { writeFixtureAsync } from "../lib/emit.ts";
import type { Rng } from "../lib/prng.ts";

Object.assign(process.env, SYNTHETIC_ENV);
const { requestValidation } = await import("../legacy/src/shared/pipes/validation.pipe.ts");
const dtos = await import("../legacy/src/payroll/dto/payroll.dto.ts");

const pipe = requestValidation();
const BODIES = {
  structure: dtos.SalaryStructureBody,
  leaveType: dtos.LeaveTypeBody,
  leaveRequest: dtos.LeaveRequestBody,
  leaveDecision: dtos.LeaveDecisionBody,
  balances: dtos.LeaveBalancesBody,
  time: dtos.StaffTimeBody,
  shifts: dtos.StaffShiftsBody,
  run: dtos.PayRunBody,
  line: dtos.PayslipLineBody,
  claim: dtos.ClaimBody,
  claimDecision: dtos.ClaimDecisionBody,
  myLeave: dtos.MyLeaveBody,
} as const;
const QUERIES = { list: dtos.PayrollListQueryDto, date: dtos.PayrollDateQueryDto } as const;
type Dto = keyof typeof BODIES | keyof typeof QUERIES;

const texts = (r: Rng): string =>
  r.pick([
    "",
    " ",
    "  Pension  ",
    "House rent",
    "a\u00a0b",
    "x".repeat(40),
    "x".repeat(60),
    "x".repeat(61),
    "x".repeat(80),
    "x".repeat(81),
    "x".repeat(120),
    "x".repeat(121),
    "x".repeat(200),
    "x".repeat(201),
    "x".repeat(300),
    "x".repeat(301),
    "😀".repeat(60),
    "😀".repeat(61),
    "x".repeat(64),
    "x".repeat(65),
    "approved",
    "rejected",
    "pending",
    "allowance",
    "deduction",
    "earning",
    "present",
    "absent",
    "paid",
    "all",
    "Approved",
    "st-1",
  ]);
const numbers = (r: Rng): unknown =>
  r.pick([
    0,
    1,
    -1,
    2,
    6,
    7,
    12,
    13,
    30,
    31,
    366,
    367,
    2000,
    2026,
    1999,
    2100,
    2101,
    3.5,
    100_000,
    2_200_000,
    "3",
    "abc",
    "",
    " ",
    true,
    false,
    null,
    [],
    [2],
    {},
    "1e2",
    " 7 ",
    2 ** 40,
  ]);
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
const yearText = (r: Rng): string =>
  r.pick([
    "",
    " ",
    "2026",
    "2000",
    "2100",
    "1999",
    "2101",
    "20.5",
    "abc",
    "0",
    "-1",
    " 2026 ",
    "1e3",
  ]);
const dates = (r: Rng): unknown =>
  r.pick([
    "2026-01-05",
    "2026-02-28",
    "2026-02-31",
    "2026-13-45",
    "0000-00-00",
    "2026-1-5",
    "26-01-05",
    "2026-01-05\n",
    " 2026-01-05",
    "2026-01-05T00:00:00Z",
    "",
    null,
    5,
    "٢٠٢٦-٠١-٠٥",
  ]);
const clocks = (r: Rng): unknown =>
  r.pick(["08:00", "17:30", "24:00", "23:59", "8:00", "08:60", "", " 08:00", "08:00:00", null, 5]);
const bools = (r: Rng): unknown => r.pick([true, false, "true", "false", 1, 0, null, "yes", []]);

const mix = (r: Rng, make: (r: Rng) => unknown, valid: unknown[]): unknown =>
  r.chance(0.82) ? r.pick(valid) : make(r);

const SCALARS: Record<string, (r: Rng) => unknown> = {
  staffId: (r) => mix(r, texts, ["st-1", "st-2"]),
  typeId: (r) => mix(r, texts, ["lt-1"]),
  slipId: (r) => mix(r, texts, ["sl-1"]),
  effectiveFrom: (r) => mix(r, dates, ["2026-01-05", "2026-02-01"]),
  basicAmount: (r) => mix(r, numbers, [0, 2_200_000]),
  amount: (r) => mix(r, numbers, [1, 100_000, 2_500]),
  bankName: (r) => mix(r, texts, ["First Bank", "  "]),
  bankAccount: (r) => mix(r, texts, ["123456"]),
  name: (r) => mix(r, texts, ["Casual leave", "  Sick  "]),
  label: (r) => mix(r, texts, ["Pension", "Taxi to the bank", "  House   rent "]),
  note: (r) => mix(r, texts, ["ok", ""]),
  reason: (r) => mix(r, texts, ["flu", ""]),
  paid: (r) => mix(r, bools, [true, false]),
  daysPerYear: (r) => mix(r, numbers, [0, 12, 366]),
  from: (r) => mix(r, dates, ["2026-01-05"]),
  to: (r) => mix(r, dates, ["2026-01-09", "2026-02-03"]),
  date: (r) => mix(r, dates, ["2026-01-05"]),
  decision: (r) => mix(r, texts, ["approved", "rejected"]),
  kind: (r) => mix(r, texts, ["allowance", "deduction", "earning"]),
  state: (r) => mix(r, texts, ["present", "absent"]),
  year: (r) => mix(r, numbers, [2026, 2000, 2100]),
  month: (r) => mix(r, numbers, [1, 6, 12]),
  days: (r) => mix(r, numbers, [0, 5, 366]),
  weekday: (r) => mix(r, numbers, [0, 3, 6]),
  start: (r) => mix(r, clocks, ["08:00", "09:30"]),
  end: (r) => mix(r, clocks, ["16:00", "17:30", "07:00"]),
};

// A nested list: each entry is an object of the nested class's fields, now and then corrupted.
const NESTED: Record<string, { fields: string[]; max: number }> = {
  components: { fields: ["kind", "label", "amount"], max: 30 },
  grants: { fields: ["typeId", "days"], max: 30 },
  marks: { fields: ["staffId", "state", "note"], max: 500 },
};
const NESTED_DAYS = ["weekday", "start", "end"];

function entry(r: Rng, fields: string[]): unknown {
  if (r.chance(0.06)) return r.pick([null, 5, "x", [], [1]]);
  const out: Record<string, unknown> = {};
  for (const key of fields) {
    if (r.chance(0.85)) out[key] = SCALARS[key]?.(r) ?? texts(r);
  }
  return out;
}

function list(r: Rng, fields: string[], max: number): unknown {
  if (r.chance(0.08)) return r.pick([null, "x", 5, {}, true]);
  const size = r.pick([0, 1, 1, 2, 3, max, max + 1]);
  return Array.from({ length: Math.min(size, max + 1) }, () => entry(r, fields));
}

const OF: Record<Dto, readonly string[]> = {
  structure: ["staffId", "effectiveFrom", "basicAmount", "bankName", "bankAccount", "components"],
  leaveType: ["name", "paid", "daysPerYear"],
  leaveRequest: ["staffId", "typeId", "from", "to", "reason"],
  leaveDecision: ["decision", "note"],
  balances: ["staffId", "year", "grants"],
  time: ["date", "marks"],
  shifts: ["staffId", "days"],
  run: ["year", "month"],
  line: ["slipId", "kind", "label", "amount"],
  claim: ["staffId", "date", "label", "amount"],
  claimDecision: ["decision", "note"],
  myLeave: ["typeId", "from", "to", "reason"],
  list: ["status", "year", "staffId", "limit", "offset"],
  date: ["date", "year", "staffId"],
};

const wholeBodies: unknown[] = [null, undefined, [], [1], "x", 5, true];

await writeFixtureAsync(
  "payroll_dto",
  "legacy/src/payroll/dto/payroll.dto.ts",
  (r) => {
    const dto = r.pick(Object.keys(OF) as Dto[]);
    const isQuery = dto in QUERIES;
    if (!isQuery && r.chance(0.03)) return { dto, body: r.pick(wholeBodies) };
    const body: Record<string, unknown> = {};
    for (const key of OF[dto]) {
      if (!r.chance(0.9)) continue;
      if (isQuery) {
        body[key] =
          key === "limit" || key === "offset"
            ? pageText(r)
            : key === "year"
              ? yearText(r)
              : key === "status"
                ? r.pick(["pending", "approved", "rejected", "paid", "all", "", "bogus"])
                : key === "date"
                  ? String(dates(r) ?? "")
                  : texts(r);
      } else if (key in NESTED) {
        const nested = NESTED[key]!;
        body[key] = list(r, nested.fields, nested.max);
      } else if (key === "days" && dto === "shifts") {
        body[key] = list(r, NESTED_DAYS, 7);
      } else {
        body[key] = r.chance(0.05)
          ? r.pick([null, 5, 0, -1, 3.5, true, {}, [], ["a"]])
          : SCALARS[key]!(r);
      }
    }
    if (r.chance(0.05)) body.unknown = "x";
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
  1200,
);
