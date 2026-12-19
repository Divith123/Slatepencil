import { readFromApi } from "@/lib/api/read";
import type {
  CurrentSalary,
  LeaveRequest,
  LeaveType,
  PayRunSummary,
  Reimbursement,
  StaffDayMark,
} from "@/lib/domain/payroll";
import type { MyPayrollDto } from "./payroll-api";

/** The leave kinds on file, drawn on the server. */
export const loadLeaveTypes = () =>
  readFromApi<{ types: LeaveType[]; currency: string }>(
    "/v1/payroll/leave/types",
    (payload) => ({
      types: (payload.types as LeaveType[]) ?? [],
      currency: String(payload.currency ?? ""),
    }),
    { types: [], currency: "" },
  );

/** The leave asks on file, newest first, drawn on the server. */
export const loadLeaveRequests = () =>
  readFromApi<{ requests: LeaveRequest[]; total: number; currency: string }>(
    "/v1/payroll/leave/requests?limit=100",
    (payload) => ({
      requests: (payload.requests as LeaveRequest[]) ?? [],
      total: Number(payload.total) || 0,
      currency: String(payload.currency ?? ""),
    }),
    { requests: [], total: 0, currency: "" },
  );

/** How everyone's day went, drawn on the server for today. */
export const loadStaffTime = () =>
  readFromApi<{ date: string; today: string; currency: string; marks: StaffDayMark[] } | null>(
    "/v1/payroll/time",
    (payload) =>
      payload as unknown as {
        date: string;
        today: string;
        currency: string;
        marks: StaffDayMark[];
      },
    null,
  );

/** What each person is paid now, drawn on the server. */
export const loadStructures = () =>
  readFromApi<{ staff: CurrentSalary[]; currency: string }>(
    "/v1/payroll/structures",
    (payload) => ({
      staff: (payload.staff as CurrentSalary[]) ?? [],
      currency: String(payload.currency ?? ""),
    }),
    { staff: [], currency: "" },
  );

/** The pay runs on file, newest period first, drawn on the server. */
export const loadRuns = () =>
  readFromApi<{ runs: PayRunSummary[]; total: number; currency: string }>(
    "/v1/payroll/runs?limit=100",
    (payload) => ({
      runs: (payload.runs as PayRunSummary[]) ?? [],
      total: Number(payload.total) || 0,
      currency: String(payload.currency ?? ""),
    }),
    { runs: [], total: 0, currency: "" },
  );

/** The claims on file, newest first, drawn on the server. */
export const loadClaims = () =>
  readFromApi<{ claims: Reimbursement[]; total: number; currency: string }>(
    "/v1/payroll/claims?limit=100",
    (payload) => ({
      claims: (payload.claims as Reimbursement[]) ?? [],
      total: Number(payload.total) || 0,
      currency: String(payload.currency ?? ""),
    }),
    { claims: [], total: 0, currency: "" },
  );

/** What the signed-in member of staff sees of their own pay, drawn on the server. */
export const loadMyPayroll = () =>
  readFromApi<MyPayrollDto | null>(
    "/v1/payroll/my/summary",
    (payload) => payload as unknown as MyPayrollDto,
    null,
  );
