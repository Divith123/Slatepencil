/**
 * Visitors and their passes, and the kinds of line the gate's log can hold. A pass is for one
 * day and one arrival, and is read however it was typed.
 */

import { CODE_ALPHABET } from "../certificates/certificates.js";
import { GATE_LIMITS } from "./window.js";

/* ------------------------------------------------------------------------- visitors and passes */

/** `7KQ2-M9XD-…`: a pass in groups of four, the way it is shown. */
export const formatPass = (code: string): string => code.match(/.{1,4}/g)?.join("-") ?? code;

/**
 * A pass as someone typed it, made comparable: capitals, no spaces or dashes, and the letters
 * people confuse with digits read as those digits. Anything that cannot be a pass is null.
 */
export function readPass(input: string): string | null {
  const code = input.toUpperCase().replace(/[\s-]/g, "").replace(/O/g, "0").replace(/[IL]/g, "1");
  if (code.length !== GATE_LIMITS.passLength) return null;
  return [...code].every((letter) => CODE_ALPHABET.includes(letter)) ? code : null;
}

export type AppointmentStatus = "expected" | "used" | "cancelled";

/**
 * Whether a pass can be used today, and if not, why, in words for the officer. A pass is for one
 * day and one arrival: used, called off, early and late passes are all refused the same way.
 */
export function passProblem(
  appointment: { status: AppointmentStatus; expectedOn: string },
  today: string,
  formatDay: (day: string) => string,
): string | null {
  if (appointment.status === "used") return "That pass has already been used.";
  if (appointment.status === "cancelled") return "That visit was called off.";
  if (appointment.expectedOn > today) {
    return `That pass is for ${formatDay(appointment.expectedOn)}, not today.`;
  }
  if (appointment.expectedOn < today) {
    return `That pass was for ${formatDay(appointment.expectedOn)} and has run out.`;
  }
  return null;
}

/** What the gate may find a visitor already inside from an earlier day: they were never checked out. */
export const overstayed = (arrivedDay: string, today: string): boolean => arrivedDay < today;

export const GATE_EVENT_KINDS = [
  "visit.in",
  "visit.out",
  "pass.issued",
  "pass.used",
  "pass.cancelled",
  "release.released",
  "release.held",
  "release.refused",
  "release.resolved",
  "release.returned",
  "permission.added",
  "permission.revoked",
] as const;
export type GateEventKind = (typeof GATE_EVENT_KINDS)[number];

export const GATE_EVENT_LABELS: Record<GateEventKind, string> = {
  "visit.in": "Visitor in",
  "visit.out": "Visitor out",
  "pass.issued": "Pass issued",
  "pass.used": "Pass used",
  "pass.cancelled": "Pass called off",
  "release.released": "Handed over",
  "release.held": "Release held",
  "release.refused": "Barred person turned away",
  "release.resolved": "Hold decided",
  "release.returned": "Brought back",
  "permission.added": "Permission added",
  "permission.revoked": "Permission withdrawn",
};

export type ReleaseOutcome = "released" | "held" | "refused";

/** What a supervisor decides about a hold. */
export type HoldResolution = "released" | "refused";
