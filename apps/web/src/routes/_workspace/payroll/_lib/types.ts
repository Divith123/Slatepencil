import type { LeaveStatus, PayRunStatus, ReimbursementStatus } from "@/lib/domain/payroll";

export type { LeaveStatus, PayRunStatus, ReimbursementStatus } from "@/lib/domain/payroll";

/** What each state of a leave ask is called and coloured on the screen. */
export const LEAVE_STATUS_LABELS: Record<LeaveStatus, string> = {
  pending: "Waiting",
  approved: "Approved",
  rejected: "Declined",
  cancelled: "Taken back",
};

export const LEAVE_STATUS_COLORS: Record<LeaveStatus, "amber" | "green" | "red" | "gray"> = {
  pending: "amber",
  approved: "green",
  rejected: "red",
  cancelled: "gray",
};

/** What each state of a pay run is called and coloured on the screen. */
export const RUN_STATUS_LABELS: Record<PayRunStatus, string> = {
  draft: "Draft",
  reviewed: "Reviewed",
  approved: "Approved",
  posted: "Posted",
};

export const RUN_STATUS_COLORS: Record<PayRunStatus, "gray" | "sky" | "violet" | "green"> = {
  draft: "gray",
  reviewed: "sky",
  approved: "violet",
  posted: "green",
};

/** What each state of a claim is called and coloured on the screen. */
export const CLAIM_STATUS_LABELS: Record<ReimbursementStatus, string> = {
  pending: "Waiting",
  approved: "Approved",
  rejected: "Declined",
  paid: "Paid",
};

export const CLAIM_STATUS_COLORS: Record<ReimbursementStatus, "amber" | "sky" | "red" | "green"> = {
  pending: "amber",
  approved: "sky",
  rejected: "red",
  paid: "green",
};

/** The weekdays a shift may name, numbered as the API numbers them: 0 is Sunday. */
export const WEEKDAY_OPTIONS = [
  { value: "1", label: "Monday" },
  { value: "2", label: "Tuesday" },
  { value: "3", label: "Wednesday" },
  { value: "4", label: "Thursday" },
  { value: "5", label: "Friday" },
  { value: "6", label: "Saturday" },
  { value: "0", label: "Sunday" },
] as const;

export const WEEKDAY_NAMES: Record<number, string> = {
  0: "Sunday",
  1: "Monday",
  2: "Tuesday",
  3: "Wednesday",
  4: "Thursday",
  5: "Friday",
  6: "Saturday",
};

/** The months of a pay run, numbered as the API numbers them: 1 is January. */
export const MONTH_OPTIONS = [
  { value: "1", label: "January" },
  { value: "2", label: "February" },
  { value: "3", label: "March" },
  { value: "4", label: "April" },
  { value: "5", label: "May" },
  { value: "6", label: "June" },
  { value: "7", label: "July" },
  { value: "8", label: "August" },
  { value: "9", label: "September" },
  { value: "10", label: "October" },
  { value: "11", label: "November" },
  { value: "12", label: "December" },
] as const;

export const MONTH_NAMES: Record<number, string> = Object.fromEntries(
  MONTH_OPTIONS.map((one) => [Number(one.value), one.label]),
);
