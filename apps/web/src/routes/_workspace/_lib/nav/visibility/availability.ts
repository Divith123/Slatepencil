import type { InstitutionType } from "@/lib/institution";

import type { Capability, NavEntry } from "../types";

/**
 * Whether an institution has a module: `yes`, `optional` (its type leaves it out but it can be
 * switched on with a capability) or `no` (it does not apply). There is no type that sees everything:
 * an institution of unknown type starts with the least and adds what it declares (spec 6, 12.5 G).
 */
export type Availability = "yes" | "optional" | "no";

/**
 * What a kind of institution does that its type alone does not say (spec 6). Only what the spec's
 * table states plainly is listed; a sensitive capability is never implied by a name.
 * FUTURE(spec 6): the table also says what several kinds do differently without naming a capability
 * (a pre-school's daily care and pickup, a polytechnic's workshops, a language school's levels).
 * They need their own pages before they need a capability, so they are not guessed here.
 */
const KIND_CAPABILITIES: Record<string, readonly Capability[]> = {
  k12: ["guardians", "minors"],
  primary: ["guardians", "minors"],
  secondary: ["guardians", "minors"],
  preschool: ["guardians", "minors"],
  special: ["guardians", "minors", "learning_support"],
  religious: ["guardians", "minors"],
  "junior-college": ["guardians", "minors"],
  polytechnic: ["lab", "competency_assessment", "placements", "internships"],
  "community-college": ["internships"],
  university: ["research", "credit_registration"],
  "affiliating-university": ["research", "credit_registration", "multisite"],
  "open-university": ["online_learning", "credit_registration", "research"],
  coaching: ["guardians", "minors", "rolling_cohorts"],
  skills: ["competency_assessment", "placements", "internships", "rolling_cohorts"],
  language: ["rolling_cohorts"],
  "arts-academy": [],
  "sports-academy": ["sports", "minors", "safeguarding"],
};

/**
 * The capabilities an institution has: those its kind implies, plus any it has switched on. An
 * unknown kind implies none, so it never falls back to every module.
 */
export function capabilitiesFor(kind: string, enabled: readonly string[] = []): readonly string[] {
  return [...(KIND_CAPABILITIES[kind] ?? []), ...enabled];
}

/** Whether an institution has the module: by its kind, its type and its capabilities, in that order. */
export function availability(
  entry: Pick<NavEntry, "types" | "optionalFor" | "capability" | "exceptKinds">,
  where: { type: InstitutionType; kind: string; capabilities: readonly string[] },
): Availability {
  const declared = entry.capability !== undefined && where.capabilities.includes(entry.capability);
  // A kind that does without the module (a distance university has no buses) has it only by choice.
  if (entry.exceptKinds?.includes(where.kind)) {
    if (entry.capability === undefined) return "no";
    return declared ? "yes" : "optional";
  }
  if (entry.types === undefined || entry.types.includes(where.type)) return "yes";
  if (!entry.optionalFor?.includes(where.type)) return "no";
  return declared ? "yes" : "optional";
}
