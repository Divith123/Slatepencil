import { parseMoney, toInputValue } from "@/lib/domain/money";
import {
  normalizeChargeNames,
  type ScholarshipKind,
  type SchemeDto,
  type SchemeInput,
} from "@/lib/domain/scholarships";

/** A scheme as it is typed: every number is text until it is sent. */
export interface SchemeDraft {
  name: string;
  funder: string;
  description: string;
  eligibility: string;
  kind: ScholarshipKind;
  /** The share it takes off, in percent: `12.5`. */
  percent: string;
  /** The sum it gives, as money is typed. */
  amount: string;
  /** Kinds of charge it touches, separated by commas; empty for any. */
  chargeNames: string;
  validFrom: string | null;
  validTo: string | null;
  budget: string;
  seats: string;
}

export const blankDraft = (): SchemeDraft => ({
  name: "",
  funder: "",
  description: "",
  eligibility: "",
  kind: "percent",
  percent: "",
  amount: "",
  chargeNames: "",
  validFrom: null,
  validTo: null,
  budget: "",
  seats: "",
});

/** The share typed, in hundredths of a percent; `NaN` when it is not a number with at most two decimals. */
export function basisPointsOf(text: string): number {
  const clean = text.trim().replace(",", ".");
  return /^\d+(\.\d{1,2})?$/.test(clean) ? Math.round(Number(clean) * 100) : Number.NaN;
}

const whole = (text: string): number => {
  const clean = text.trim();
  return /^\d+$/.test(clean) ? Number(clean) : Number.NaN;
};

/** What the server is sent. Anything not understood becomes `NaN`, which the shared rules turn into a sentence. */
export function toInput(draft: SchemeDraft, currency: string): SchemeInput {
  return {
    name: draft.name.trim(),
    description: draft.description.trim(),
    funder: draft.funder.trim(),
    eligibility: draft.eligibility.trim(),
    kind: draft.kind,
    value:
      draft.kind === "percent"
        ? basisPointsOf(draft.percent)
        : (parseMoney(draft.amount, currency) ?? Number.NaN),
    chargeNames: normalizeChargeNames(draft.chargeNames.split(",")),
    validFrom: draft.validFrom ?? "",
    validTo: draft.validTo ?? "",
    budget: draft.budget.trim() === "" ? null : (parseMoney(draft.budget, currency) ?? Number.NaN),
    seats: draft.seats.trim() === "" ? null : whole(draft.seats),
  };
}

export function draftOf(scheme: SchemeDto, currency: string): SchemeDraft {
  return {
    name: scheme.name,
    funder: scheme.funder,
    description: scheme.description,
    eligibility: scheme.eligibility,
    kind: scheme.kind,
    percent: scheme.kind === "percent" ? String(scheme.value / 100) : "",
    amount: scheme.kind === "fixed" ? toInputValue(scheme.value, currency) : "",
    chargeNames: scheme.chargeNames.join(", "),
    validFrom: scheme.validFrom,
    validTo: scheme.validTo,
    budget: scheme.budget === null ? "" : toInputValue(scheme.budget, currency),
    seats: scheme.seats === null ? "" : String(scheme.seats),
  };
}

/** Whether two drafts say the same thing, so a save would change nothing. */
export const sameDraft = (a: SchemeDraft, b: SchemeDraft): boolean =>
  (Object.keys(a) as (keyof SchemeDraft)[]).every((key) => a[key] === b[key]);
