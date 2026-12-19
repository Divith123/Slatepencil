/**
 * The rules of the hostel that the API enforces and the screens explain: what a night's roll can
 * say, when a leave covers a night, and what makes a leave fit to save. Dates are `YYYY-MM-DD`
 * days in the institution's own time zone, so comparing them as text is comparing them in order.
 */

import { isDay } from "../calendar/calendar.js";

export const HOSTEL_LIMITS = {
  nameMax: 80,
  codeMax: 12,
  labelMax: 20,
  phoneMax: 40,
  reasonMax: 300,
  noteMax: 300,
  collectedByMax: 120,
  floorMin: -5,
  floorMax: 99,
  /** Beds that can be made together when a room is added. */
  bedsPerRoomMax: 20,
  /** The longest leave that can be asked for in one go. */
  leaveMaxNights: 90,
} as const;

/** What a person on duty records for a resident. Anything else a night can show is worked out. */
export type RollMark = "present" | "absent";

/** `waiting` is nobody having recorded the resident yet; `on_leave` is an approved leave covering the night. */
export type NightState = RollMark | "on_leave" | "waiting";

export type LeaveStatus = "requested" | "approved" | "rejected" | "cancelled";

export type LeaveDecision = "approve" | "reject";

/** The nights a leave covers: from `leavesOn` up to, but not including, `returnsOn`. */
export interface LeaveSpan {
  leavesOn: string;
  returnsOn: string;
}

const MS_PER_DAY = 86_400_000;

/** How many nights a leave covers. */
export function leaveNights(span: LeaveSpan): number {
  return Math.round(
    (Date.parse(`${span.returnsOn}T00:00:00Z`) - Date.parse(`${span.leavesOn}T00:00:00Z`)) /
      MS_PER_DAY,
  );
}

/** Whether the resident sleeps away on this night under the leave: they are back on `returnsOn`. */
export function awayOn(span: LeaveSpan, night: string): boolean {
  return span.leavesOn <= night && night < span.returnsOn;
}

/**
 * What a night shows for one resident. Whoever is on duty has the last word: a recorded mark wins,
 * then an approved leave, and otherwise nobody has accounted for them yet.
 */
export function nightState(mark: RollMark | null, onApprovedLeave: boolean): NightState {
  if (mark) return mark;
  return onApprovedLeave ? "on_leave" : "waiting";
}

/** How a night's rows add up: the figures the person on duty reads first. */
export function nightCounts(rows: readonly { state: NightState }[]): NightCountsDto {
  const counts: NightCountsDto = { present: 0, absent: 0, onLeave: 0, waiting: 0 };
  for (const row of rows) {
    if (row.state === "present") counts.present += 1;
    else if (row.state === "absent") counts.absent += 1;
    else if (row.state === "on_leave") counts.onLeave += 1;
    else counts.waiting += 1;
  }
  return counts;
}

/** Whether a resident still has to be dealt with tonight: nobody has accounted for them, or they are absent. */
export const needsAttention = (state: NightState): boolean =>
  state === "waiting" || state === "absent";

/** Whether a leave can still be decided or called off, by where it stands. */
export const canDecide = (status: LeaveStatus): boolean => status === "requested";
export const canCancel = (status: LeaveStatus): boolean =>
  status === "requested" || status === "approved";

/** What stops a leave from being saved, in words for the person filling it in. */
export function leaveProblems(input: LeaveSpan & { today: string }): string[] {
  const problems: string[] = [];
  if (!isDay(input.leavesOn)) problems.push("Choose the day they leave.");
  if (!isDay(input.returnsOn)) problems.push("Choose the day they are back.");
  if (problems.length > 0) return problems;
  if (input.leavesOn < input.today) problems.push("A leave cannot start in the past.");
  if (input.returnsOn <= input.leavesOn) {
    problems.push("They must be back after the day they leave.");
  } else if (leaveNights(input) > HOSTEL_LIMITS.leaveMaxNights) {
    problems.push(`A leave can be at most ${HOSTEL_LIMITS.leaveMaxNights} nights.`);
  }
  return problems;
}

/** One resident in a bed, as the bed shows them. */
interface OccupantDto {
  allocationId: string;
  studentId: string;
  studentName: string;
  admissionNumber: string;
  className: string;
  since: string;
}

export interface BedDto {
  id: string;
  label: string;
  active: boolean;
  occupant: OccupantDto | null;
}

export interface RoomDto {
  id: string;
  label: string;
  floor: number;
  active: boolean;
  beds: BedDto[];
}

export interface BuildingDto {
  id: string;
  name: string;
  code: string;
  wardenName: string;
  wardenPhone: string;
  active: boolean;
  rooms: RoomDto[];
  /** Beds that can be given out: active beds in active rooms. */
  capacity: number;
  /** Beds with someone in them. */
  occupied: number;
}

/** One stay: a resident in a bed from one day until they left, or still. */
export interface StayDto {
  id: string;
  studentId: string;
  studentName: string;
  admissionNumber: string;
  className: string;
  bedId: string;
  bedLabel: string;
  roomId: string;
  roomLabel: string;
  buildingId: string;
  buildingName: string;
  startedOn: string;
  endedOn: string | null;
}

/** Someone who could be given a bed: enough to choose the right person, and nothing more. */
export interface CandidateDto {
  id: string;
  name: string;
  detail: string;
}

export interface NightRowDto {
  studentId: string;
  studentName: string;
  admissionNumber: string;
  className: string;
  buildingName: string;
  roomLabel: string;
  bedLabel: string;
  state: NightState;
  note: string;
}

export interface NightCountsDto {
  present: number;
  absent: number;
  onLeave: number;
  waiting: number;
}

/** The roll of one night: every current resident and where they stand. */
export interface RollCallDto {
  night: string;
  rows: NightRowDto[];
  counts: NightCountsDto;
}

export interface LeaveDto extends LeaveSpan {
  id: string;
  studentId: string;
  studentName: string;
  admissionNumber: string;
  nights: number;
  reason: string;
  collectedBy: string;
  status: LeaveStatus;
  decidedAt: string | null;
  decisionNote: string;
  createdAt: string;
}
