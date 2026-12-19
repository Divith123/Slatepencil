import { apiArea, callApi } from "@/lib/api/client";
import type {
  CurrentSalary,
  LeaveBalance,
  LeaveRequest,
  LeaveType,
  PayRunSummary,
  Payslip,
  Reimbursement,
  SalaryStructure,
  StaffDayMark,
} from "@/lib/domain/payroll";

const send = apiArea("/v1/payroll", "The payroll could not be reached.");

/** The shape every payroll read returns, with the currency the amounts are in. */
interface WithCurrency {
  currency: string;
}

// The DTOs the API returns, spelled out where the shared package does not carry them.
export interface LeaveTypesDto extends WithCurrency {
  types: LeaveType[];
}
export interface StaffTimeDto extends WithCurrency {
  date: string;
  today: string;
  marks: StaffDayMark[];
}
export interface StaffShiftsDto extends WithCurrency {
  shifts: {
    staffId: string;
    staffName: string;
    days: { weekday: number; start: string; end: string }[];
  }[];
}
export interface SalariesDto extends WithCurrency {
  staff: CurrentSalary[];
}
export interface SalaryVersionsDto extends WithCurrency {
  versions: SalaryStructure[];
}
export interface PayRunDetailDto extends WithCurrency {
  run: PayRunSummary;
  payslips: Payslip[];
}
export interface ClaimsDto extends WithCurrency {
  total: number;
  claims: Reimbursement[];
}
export interface MyPayrollDto extends WithCurrency {
  today: string;
  staff: { id: string; name: string } | null;
  year: number;
  balances: LeaveBalance[];
  requests: LeaveRequest[];
  payslips: Payslip[];
  claims: Reimbursement[];
}

const post = (body?: unknown) => ({
  method: "POST",
  body: body === undefined ? undefined : JSON.stringify(body),
});

// Leave kinds

export async function createLeaveType(body: {
  name: string;
  paid: boolean;
  daysPerYear: number;
}): Promise<LeaveTypesDto> {
  return (await (await send("/leave/types", post(body))).json()) as LeaveTypesDto;
}

export async function updateLeaveType(
  id: string,
  body: { name: string; paid: boolean; daysPerYear: number },
): Promise<LeaveTypesDto> {
  return (await (
    await send(`/leave/types/${encodeURIComponent(id)}`, {
      method: "PATCH",
      body: JSON.stringify(body),
    })
  ).json()) as LeaveTypesDto;
}

// Leave asks

export async function decideLeaveRequest(
  id: string,
  decision: "approved" | "rejected",
  note: string,
): Promise<{ request: LeaveRequest }> {
  return (await (
    await send(`/leave/requests/${encodeURIComponent(id)}/decision`, post({ decision, note }))
  ).json()) as { request: LeaveRequest };
}

export async function cancelLeaveRequest(id: string): Promise<void> {
  await send(`/leave/requests/${encodeURIComponent(id)}/cancel`, post({}));
}

// Staff time

export async function fetchStaffTime(date: string): Promise<StaffTimeDto> {
  return (await (await send(`/time?date=${encodeURIComponent(date)}`)).json()) as StaffTimeDto;
}

export async function saveStaffTime(
  date: string,
  marks: { staffId: string; state: "present" | "absent" | null; note?: string }[],
): Promise<StaffTimeDto> {
  return (await (
    await send("/time", { method: "PUT", body: JSON.stringify({ date, marks }) })
  ).json()) as StaffTimeDto;
}

export async function fetchShifts(): Promise<StaffShiftsDto> {
  return (await (await send("/shifts")).json()) as StaffShiftsDto;
}

export async function saveShifts(
  staffId: string,
  days: { weekday: number; start: string; end: string }[],
): Promise<StaffShiftsDto> {
  return (await (
    await send("/shifts", { method: "PUT", body: JSON.stringify({ staffId, days }) })
  ).json()) as StaffShiftsDto;
}

// Salary structures

export async function fetchSalaryVersions(staffId: string): Promise<SalaryVersionsDto> {
  return (await (
    await send(`/structures/${encodeURIComponent(staffId)}`)
  ).json()) as SalaryVersionsDto;
}

export async function createSalary(body: {
  staffId: string;
  effectiveFrom: string;
  basicAmount: number;
  bankName?: string;
  bankAccount?: string;
  components: { kind: "allowance" | "deduction"; label: string; amount: number }[];
}): Promise<SalariesDto> {
  return (await (await send("/structures", post(body))).json()) as SalariesDto;
}

// Pay runs

export async function fetchRun(id: string): Promise<PayRunDetailDto> {
  return (await (await send(`/runs/${encodeURIComponent(id)}`)).json()) as PayRunDetailDto;
}

export async function createRun(year: number, month: number): Promise<PayRunDetailDto> {
  return (await (await send("/runs", post({ year, month }))).json()) as PayRunDetailDto;
}

export async function deleteRun(id: string): Promise<void> {
  await send(`/runs/${encodeURIComponent(id)}`, { method: "DELETE" });
}

export async function addRunLine(
  runId: string,
  body: { slipId: string; kind: "earning" | "deduction"; label: string; amount: number },
): Promise<PayRunDetailDto> {
  return (await (
    await send(`/runs/${encodeURIComponent(runId)}/lines`, post(body))
  ).json()) as PayRunDetailDto;
}

export async function removeRunLine(runId: string, lineId: string): Promise<PayRunDetailDto> {
  return (await (
    await send(`/runs/${encodeURIComponent(runId)}/lines/${encodeURIComponent(lineId)}`, {
      method: "DELETE",
    })
  ).json()) as PayRunDetailDto;
}

export async function reviewRun(id: string): Promise<PayRunDetailDto> {
  return (await (
    await send(`/runs/${encodeURIComponent(id)}/review`, post({}))
  ).json()) as PayRunDetailDto;
}

export async function approveRun(id: string): Promise<PayRunDetailDto> {
  return (await (
    await send(`/runs/${encodeURIComponent(id)}/approve`, post({}))
  ).json()) as PayRunDetailDto;
}

export async function postRun(id: string): Promise<PayRunDetailDto> {
  return (await (
    await send(`/runs/${encodeURIComponent(id)}/post`, post({}))
  ).json()) as PayRunDetailDto;
}

// Claims

export async function createClaim(body: {
  staffId: string;
  date: string;
  label: string;
  amount: number;
}): Promise<ClaimsDto> {
  return (await (await send("/claims", post(body))).json()) as ClaimsDto;
}

export async function decideClaim(
  id: string,
  decision: "approved" | "rejected",
  note: string,
): Promise<ClaimsDto> {
  return (await (
    await send(`/claims/${encodeURIComponent(id)}/decision`, post({ decision, note }))
  ).json()) as ClaimsDto;
}

export async function cancelClaim(id: string): Promise<void> {
  await send(`/claims/${encodeURIComponent(id)}/cancel`, post({}));
}

// Self-service

export async function askForLeave(body: {
  typeId: string;
  from: string;
  to: string;
  reason?: string;
}): Promise<MyPayrollDto> {
  return (await (await send("/my/leave", post(body))).json()) as MyPayrollDto;
}

export async function takeLeaveBack(id: string): Promise<MyPayrollDto> {
  return (await (
    await send(`/my/leave/${encodeURIComponent(id)}/cancel`, post({}))
  ).json()) as MyPayrollDto;
}

export async function fileMyClaim(body: {
  date: string;
  label: string;
  amount: number;
}): Promise<MyPayrollDto> {
  return (await (await send("/my/claims", post(body))).json()) as MyPayrollDto;
}

export async function takeClaimBack(id: string): Promise<MyPayrollDto> {
  return (await (
    await send(`/my/claims/${encodeURIComponent(id)}/cancel`, post({}))
  ).json()) as MyPayrollDto;
}

// People

/** A person on the staff list, as the pickers in the forms name them. */
export interface StaffOption {
  id: string;
  name: string;
  detail: string;
}

/** The staff list, as the pickers in the forms name them. */
export async function fetchStaffOptions(): Promise<StaffOption[]> {
  const reply = await callApi("/v1/staff?sort=name&limit=200");
  if (!reply.ok) throw new Error("The staff list could not be loaded.");
  const page = (await reply.json()) as {
    staff: { id: string; firstName: string; lastName: string; designation: string }[];
  };
  return page.staff.map((one) => ({
    id: one.id,
    name: [one.firstName, one.lastName].filter(Boolean).join(" ").trim(),
    detail: one.designation,
  }));
}
