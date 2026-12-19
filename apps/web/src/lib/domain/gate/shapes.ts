/** The shapes the gate's answers take on their way to the screens. */

import type { HoldReason } from "./release.js";
import type { GateEventKind, AppointmentStatus, ReleaseOutcome } from "./visitors.js";
import type { PickupEffect, PickupWindow } from "./window.js";

/* ------------------------------------------------------------------------------ the shapes */

export interface VisitDto {
  id: string;
  visitorName: string;
  visitorPhone: string;
  organisation: string;
  purpose: string;
  hostName: string;
  badgeNo: string;
  idSeen: string;
  notes: string;
  arrivedAt: string;
  leftAt: string | null;
  /** Arrived on an appointment with a pass. */
  withPass: boolean;
  /** Still inside from an earlier day: nobody checked them out. */
  overstayed: boolean;
}

export interface AppointmentDto {
  id: string;
  visitorName: string;
  visitorPhone: string;
  organisation: string;
  purpose: string;
  hostName: string;
  expectedOn: string;
  expectedFrom: string | null;
  expectedUntil: string | null;
  status: AppointmentStatus;
  /** The last four letters of the pass, to tell two apart. The pass itself is shown once, when issued. */
  passTail: string;
  usedAt: string | null;
}

export interface IssuedPassDto {
  appointment: AppointmentDto;
  /** Shown once. Only a keyed hash of it is kept. */
  pass: string;
}

/** Someone who may collect the child now, with what the officer needs to check them. */
interface AuthorisedPersonDto {
  grantId: string;
  name: string;
  relation: string;
  phone: string;
  idHint: string;
  /** Until when this permission holds today, if it ends today: "15:30". */
  untilTime: string | null;
}

export interface LookupDto {
  studentId: string;
  name: string;
  /** Tells two with the same name apart. */
  admissionNumber: string;
  className: string;
  /** Released today and not back yet. */
  out: { to: string; at: string } | null;
  holdOpen: boolean;
  authorisedNow: AuthorisedPersonDto[];
  /** Who must not be handed them now. Names only: why is for the people who manage permissions. */
  barredNow: string[];
}

export interface ReleaseResultDto {
  releaseId: string;
  /** `refused` is a barred person turned away by rule: nothing waits for a supervisor to decide. */
  outcome: "released" | "held" | "refused";
  /** What the officer says or does next. */
  message: string;
  reason: HoldReason | null;
}

export interface ReleaseDto {
  id: string;
  studentId: string;
  studentName: string;
  className: string;
  releasedTo: string;
  relation: string;
  outcome: ReleaseOutcome;
  reason: HoldReason | null;
  message: string;
  idChecked: boolean;
  idNote: string;
  officerName: string;
  at: string;
  returnedAt: string | null;
  resolvedAt: string | null;
  resolvedByName: string;
  resolutionNote: string;
}

export interface PickupPermissionDto extends PickupWindow {
  id: string;
  studentId: string;
  studentName: string;
  admissionNumber: string;
  className: string;
  effect: PickupEffect;
  personName: string;
  guardianId: string | null;
  relation: string;
  phone: string;
  idHint: string;
  note: string;
  revokedAt: string | null;
  /** Holds now, at the institution. */
  holdsNow: boolean;
  revokedNote: string;
  createdAt: string;
}

export interface GateEventDto {
  id: string;
  at: string;
  kind: GateEventKind;
  summary: string;
  actorName: string;
}

export interface GateTodayDto {
  day: string;
  inside: number;
  overstayed: number;
  expectedToday: number;
  childrenOut: number;
  openHolds: number;
  /** Barred people who tried to collect a child today: the supervisor should know of each. */
  barredAttempts: number;
}

/** A child as the permissions screen finds them, with the guardians a permission can be given to. */
export interface PickupChildDto {
  id: string;
  name: string;
  admissionNumber: string;
  className: string;
  guardians: { id: string; name: string; relation: string; phone: string }[];
}
