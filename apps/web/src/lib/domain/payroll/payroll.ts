/**
 * Payroll and leave shapes shared by the API (which returns them) and the web app (which renders
 * them). Keeping one definition means the two can never drift. Money is always whole minor units
 * of the workspace currency; a month is a year and a number from 1 to 12.
 */

/** Where a leave request stands. A rejected or cancelled one holds no days. */
export type LeaveStatus = "pending" | "approved" | "rejected" | "cancelled";

/** Where a pay run stands. Posted is the end: the amounts have left the building. */
export type PayRunStatus = "draft" | "reviewed" | "approved" | "posted";

/** How a staff member was marked for one day. Leave is not here: an approved request marks it. */
export type StaffDayState = "present" | "absent";

/** Whether a payslip line pays more in or holds part of the pay back. */
type PayslipLineKind = "earning" | "deduction";

/** Whether a recurring part of a salary adds to the pay or holds part of it back. */
type SalaryComponentKind = "allowance" | "deduction";

/** Where a reimbursement claim stands. Paid means a posted pay run carried it out. */
export type ReimbursementStatus = "pending" | "approved" | "rejected" | "paid";

/** One kind of leave the institution grants, with what a year of it is worth by default. */
export interface LeaveType {
  id: string;
  name: string;
  paid: boolean;
  daysPerYear: number;
}

/** How much of one kind of leave one person has left for one year. */
export interface LeaveBalance {
  typeId: string;
  typeName: string;
  paid: boolean;
  /** The days granted for the year. */
  granted: number;
  /** The days approved requests have already spent. */
  taken: number;
  /** What is left: granted minus taken, never below zero on the way out. */
  left: number;
}

/** One ask for time away, as a list shows it. */
export interface LeaveRequest {
  id: string;
  staffId: string;
  staffName: string;
  typeId: string;
  typeName: string;
  paid: boolean;
  fromDate: string;
  toDate: string;
  days: number;
  reason: string;
  status: LeaveStatus;
  requestedByName: string;
  decidedByName: string;
  decidedAt: string | null;
  decisionNote: string;
}

/** One recurring part of a salary version: an allowance or a deduction, with its amount. */
interface SalaryComponent {
  kind: SalaryComponentKind;
  label: string;
  amount: number;
}

/** One version of what a person is paid, from a day on. Bank details ride only with pay. */
export interface SalaryStructure {
  id: string;
  staffId: string;
  staffName: string;
  effectiveFrom: string;
  basicAmount: number;
  components: SalaryComponent[];
  bankName: string;
  bankAccount: string;
  definedByName: string;
}

/** The salary version that pays today, with the count of the versions behind it. */
export interface CurrentSalary {
  staffId: string;
  staffName: string;
  structure: SalaryStructure | null;
  /** How many versions came before the current one, so history is visible without reading it all. */
  versions: number;
}

/** One month's pay run, as a list shows it. */
export interface PayRunSummary {
  id: string;
  year: number;
  month: number;
  status: PayRunStatus;
  people: number;
  gross: number;
  deductions: number;
  net: number;
  preparedByName: string;
  reviewedByName: string;
  approvedByName: string;
  postedByName: string;
}

/** One row of a payslip. */
interface PayslipLine {
  id: string;
  kind: PayslipLineKind;
  label: string;
  amount: number;
  /** Who added a hand-made line; empty for the ones a salary version produced. */
  addedByName: string;
}

/** What one person takes home from one run, with every row that made it. */
export interface Payslip {
  id: string;
  runId: string;
  staffId: string;
  staffName: string;
  year: number;
  month: number;
  status: PayRunStatus;
  gross: number;
  deductions: number;
  net: number;
  lines: PayslipLine[];
}

/** One reimbursement claim, as a list shows it. */
export interface Reimbursement {
  id: string;
  staffId: string;
  staffName: string;
  date: string;
  label: string;
  amount: number;
  status: ReimbursementStatus;
  requestedByName: string;
  decidedByName: string;
  decidedAt: string | null;
  decisionNote: string;
}

/** How one person's one day went, with the shift they were expected to keep. */
export interface StaffDayMark {
  staffId: string;
  staffName: string;
  /** When their day normally starts and ends this weekday; null on a rest day. */
  shift: { start: string; end: string } | null;
  /** The mark the day holds, or null when nobody marked it. */
  state: StaffDayState | null;
  /** True when an approved leave request covers this day; the mark then reads leave. */
  onLeave: boolean;
  note: string;
  markedByName: string;
}
