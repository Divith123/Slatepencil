/**
 * Scholarships and aid (master spec M40): schemes an institution offers, students' applications to
 * them, a second person's approval, and what an approved award takes off the student's fee lines.
 * The rules here are shared by the API, which enforces them, and the screens, which say what is
 * wrong before a request is sent.
 */
import { formatMoney } from "../money/money.js";

export type ScholarshipKind = "percent" | "fixed";
export type SchemeStatus = "open" | "closed";
export type AwardStatus = "pending" | "approved" | "rejected" | "revoked";

export const SCHOLARSHIP_LIMITS = {
  name: 80,
  funder: 120,
  text: 1000,
  note: 300,
  statement: 1000,
  chargeNames: 10,
  chargeName: 80,
  /** Ten thousand hundredths of a percent is the whole charge. */
  maxBasisPoints: 10_000,
} as const;

export interface SchemeInput {
  name: string;
  description: string;
  funder: string;
  eligibility: string;
  kind: ScholarshipKind;
  /** Hundredths of a percent for `percent`, minor units for `fixed`. */
  value: number;
  chargeNames: string[];
  validFrom: string;
  validTo: string;
  budget: number | null;
  seats: number | null;
}

export interface SchemeDto extends SchemeInput {
  id: string;
  status: SchemeStatus;
  /** Awards waiting for a second person, and awards in force. */
  pending: number;
  approved: number;
  /** What its awards take off charges now. */
  awarded: number;
  /** What the budget has left; null when it has no budget. */
  budgetLeft: number | null;
  createdByName: string;
  updatedAt: string;
}

export interface AdjustmentDto {
  id: string;
  /** Null once the charge has been removed. */
  chargeId: string | null;
  chargeName: string;
  chargeDueDate: string;
  amount: number;
  appliedAt: string;
  reversedAt: string | null;
  reversedFor: string;
}

export interface AwardDto {
  id: string;
  schemeId: string;
  schemeName: string;
  schemeKind: ScholarshipKind;
  schemeValue: number;
  student: { id: string; name: string; admissionNumber: string; className: string };
  status: AwardStatus;
  statement: string;
  raisedByName: string;
  raisedAt: string;
  decidedByName: string;
  decidedAt: string | null;
  decisionNote: string;
  revokedByName: string;
  revokedAt: string | null;
  revokeReason: string;
  /** What it takes off charges now. */
  awarded: number;
  /** Whether the viewer may decide it: it waits, and someone else raised it. */
  mayDecide: boolean;
  updatedAt: string;
}

/** A charge an award could not touch, and why: it already carries a concession. */
interface SkippedChargeDto {
  chargeId: string;
  chargeName: string;
  chargeDueDate: string;
  concession: number;
}

export interface AwardDetailDto extends AwardDto {
  adjustments: AdjustmentDto[];
}

/** What deciding, revoking or syncing an award did to the student's charges. */
export interface AwardOutcomeDto {
  award: AwardDetailDto;
  /** Charges it took money off in this step, and what it took. */
  applied: number;
  appliedAmount: number;
  skipped: SkippedChargeDto[];
}

export interface AwardCountsDto {
  pending: number;
  approved: number;
  rejected: number;
  revoked: number;
  /** What approved awards take off charges, over every scheme. */
  awarded: number;
}

export interface AwardListDto {
  awards: AwardDto[];
  total: number;
  counts: AwardCountsDto;
}

const dayOf = /^\d{4}-\d{2}-\d{2}$/;

/** Charge names as they are kept: trimmed, lower case, once each. */
export function normalizeChargeNames(names: readonly string[]): string[] {
  const seen = new Set<string>();
  const kept: string[] = [];
  for (const name of names) {
    const clean = name.trim().replace(/\s+/g, " ").toLowerCase();
    if (clean === "" || seen.has(clean)) continue;
    seen.add(clean);
    kept.push(clean);
  }
  return kept;
}

/** What is wrong with a scheme, in words; empty when it may be saved. */
export function schemeProblems(input: SchemeInput): string[] {
  const problems: string[] = [];
  const name = input.name.trim();
  if (name === "") problems.push("Give the scheme a name.");
  if (name.length > SCHOLARSHIP_LIMITS.name)
    problems.push(`Keep the name under ${SCHOLARSHIP_LIMITS.name} characters.`);
  if (input.funder.length > SCHOLARSHIP_LIMITS.funder)
    problems.push(`Keep the funder under ${SCHOLARSHIP_LIMITS.funder} characters.`);
  if (input.description.length > SCHOLARSHIP_LIMITS.text)
    problems.push(`Keep the description under ${SCHOLARSHIP_LIMITS.text} characters.`);
  if (input.eligibility.length > SCHOLARSHIP_LIMITS.text)
    problems.push(`Keep who may have it under ${SCHOLARSHIP_LIMITS.text} characters.`);
  if (!Number.isInteger(input.value) || input.value <= 0)
    problems.push(
      input.kind === "percent" ? "Enter the share it takes off." : "Enter the amount it gives.",
    );
  else if (input.kind === "percent" && input.value > SCHOLARSHIP_LIMITS.maxBasisPoints)
    problems.push("A scholarship cannot take off more than the whole charge.");
  const names = normalizeChargeNames(input.chargeNames);
  if (names.length > SCHOLARSHIP_LIMITS.chargeNames)
    problems.push(`Name at most ${SCHOLARSHIP_LIMITS.chargeNames} kinds of charge.`);
  if (names.some((one) => one.length > SCHOLARSHIP_LIMITS.chargeName))
    problems.push(`Keep a charge name under ${SCHOLARSHIP_LIMITS.chargeName} characters.`);
  if (!dayOf.test(input.validFrom) || !dayOf.test(input.validTo))
    problems.push("Choose the days it covers.");
  else if (input.validFrom > input.validTo) problems.push("It cannot end before it starts.");
  if (input.budget !== null && (!Number.isInteger(input.budget) || input.budget <= 0))
    problems.push("The budget must be more than nothing, or left empty for no limit.");
  if (input.seats !== null && (!Number.isInteger(input.seats) || input.seats <= 0))
    problems.push("The number of awards must be more than nothing, or left empty for no limit.");
  return problems;
}

/** What a scheme gives, in words: `50% off` or `₹10,000 in all`. */
export function describeValue(kind: ScholarshipKind, value: number, currency: string): string {
  if (kind === "fixed") return `${formatMoney(value, currency)} in all`;
  const percent = value / 100;
  return `${Number.isInteger(percent) ? percent : percent.toFixed(2).replace(/0$/, "")}% off`;
}
