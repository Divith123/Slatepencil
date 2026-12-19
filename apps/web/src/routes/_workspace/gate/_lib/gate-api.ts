import { apiArea, queryText as query } from "@/lib/api/client";
import type {
  AppointmentDto,
  GateEventDto,
  GateEventKind,
  GateTodayDto,
  HoldResolution,
  IssuedPassDto,
  LookupDto,
  PickupChildDto,
  PickupEffect,
  PickupPermissionDto,
  ReleaseDto,
  ReleaseResultDto,
  VisitDto,
} from "@/lib/domain/gate";

const gate = apiArea("/v1/gate", "The gate could not be reached.");
const pickups = apiArea("/v1/pickups", "The pickup permissions could not be reached.");

const post = (body: unknown): RequestInit => ({ method: "POST", body: JSON.stringify(body) });
const id = encodeURIComponent;

export async function fetchToday(signal?: AbortSignal): Promise<GateTodayDto> {
  return (await (await gate("/today", signal && { signal })).json()) as GateTodayDto;
}

export interface VisitsPage {
  visits: VisitDto[];
  total: number;
}

export async function fetchVisits(
  filters: { q?: string; show?: "inside" | "all" },
  offset: number,
  limit: number,
  signal?: AbortSignal,
): Promise<VisitsPage> {
  const reply = await gate(`/visits${query({ ...filters, offset, limit })}`, signal && { signal });
  return (await reply.json()) as VisitsPage;
}

export interface WalkInPayload {
  visitorName: string;
  visitorPhone?: string;
  organisation?: string;
  purpose: string;
  hostName?: string;
  badgeNo?: string;
  idSeen?: string;
}

export async function signIn(payload: WalkInPayload): Promise<VisitDto> {
  return (await (await gate("/visits", post(payload))).json()) as VisitDto;
}

export async function arriveWithPass(payload: {
  pass: string;
  badgeNo?: string;
  idSeen?: string;
}): Promise<VisitDto> {
  return (await (await gate("/visits/arrive", post(payload))).json()) as VisitDto;
}

export async function signOut(visitId: string): Promise<VisitDto> {
  return (await (await gate(`/visits/${id(visitId)}/leave`, post({}))).json()) as VisitDto;
}

export async function fetchAppointments(
  day: string | undefined,
  signal?: AbortSignal,
): Promise<{ day: string; appointments: AppointmentDto[] }> {
  const reply = await gate(`/appointments${query({ day })}`, signal && { signal });
  return (await reply.json()) as { day: string; appointments: AppointmentDto[] };
}

export interface AppointmentPayload {
  visitorName: string;
  visitorPhone?: string;
  organisation?: string;
  purpose: string;
  hostName?: string;
  expectedOn: string;
  expectedFrom?: string;
  expectedUntil?: string;
}

/** Plans a visit. The pass in the answer is shown once and cannot be read again. */
export async function planVisit(payload: AppointmentPayload): Promise<IssuedPassDto> {
  return (await (await gate("/appointments", post(payload))).json()) as IssuedPassDto;
}

export async function callOffVisit(appointmentId: string): Promise<AppointmentDto> {
  return (await (
    await gate(`/appointments/${id(appointmentId)}/cancel`, post({}))
  ).json()) as AppointmentDto;
}

export async function lookUpChild(q: string, signal?: AbortSignal): Promise<LookupDto[]> {
  const reply = await gate(`/pickup/lookup${query({ q: q.trim() })}`, { signal });
  return ((await reply.json()) as { children: LookupDto[] }).children;
}

export interface HandoverPayload {
  studentId: string;
  grantId?: string;
  name?: string;
  relation?: string;
  idChecked: boolean;
  idNote?: string;
}

export async function handOver(payload: HandoverPayload): Promise<ReleaseResultDto> {
  return (await (await gate("/pickup/release", post(payload))).json()) as ReleaseResultDto;
}

export async function fetchReleases(
  show: "open" | "today",
  signal?: AbortSignal,
): Promise<ReleaseDto[]> {
  const reply = await gate(`/releases${query({ show })}`, signal && { signal });
  return ((await reply.json()) as { releases: ReleaseDto[] }).releases;
}

export async function markBack(releaseId: string): Promise<ReleaseDto> {
  return (await (await gate(`/releases/${id(releaseId)}/return`, post({}))).json()) as ReleaseDto;
}

export async function decideHold(
  releaseId: string,
  resolution: HoldResolution,
  note: string,
): Promise<ReleaseDto> {
  const reply = await gate(`/releases/${id(releaseId)}/resolve`, post({ resolution, note }));
  return (await reply.json()) as ReleaseDto;
}

export interface LogPage {
  events: GateEventDto[];
  total: number;
}

export async function fetchLog(
  filters: { kind?: GateEventKind },
  offset: number,
  limit: number,
  signal?: AbortSignal,
): Promise<LogPage> {
  const reply = await gate(`/log${query({ ...filters, offset, limit })}`, signal && { signal });
  return (await reply.json()) as LogPage;
}

export interface PermissionsPage {
  permissions: PickupPermissionDto[];
  total: number;
}

export async function fetchPermissions(
  filters: { q?: string; show?: "current" | "all" },
  offset: number,
  limit: number,
  signal?: AbortSignal,
): Promise<PermissionsPage> {
  const reply = await pickups(
    `/permissions${query({ ...filters, offset, limit })}`,
    signal && { signal },
  );
  return (await reply.json()) as PermissionsPage;
}

export async function fetchChildren(q: string, signal?: AbortSignal): Promise<PickupChildDto[]> {
  const reply = await pickups(`/children${query({ q: q.trim() })}`, { signal });
  return ((await reply.json()) as { children: PickupChildDto[] }).children;
}

export interface PermissionPayload {
  studentId: string;
  effect: PickupEffect;
  guardianId?: string;
  personName?: string;
  relation?: string;
  phone?: string;
  idHint?: string;
  note?: string;
  validFrom?: string;
  validUntil?: string;
  weekdays?: number;
  fromTime?: string;
  untilTime?: string;
}

export async function addPermission(payload: PermissionPayload): Promise<PickupPermissionDto> {
  return (await (await pickups("/permissions", post(payload))).json()) as PickupPermissionDto;
}

export async function authoriseGuardians(studentId: string): Promise<PickupPermissionDto[]> {
  const reply = await pickups("/permissions/guardians", post({ studentId }));
  return ((await reply.json()) as { permissions: PickupPermissionDto[] }).permissions;
}

export async function withdrawPermission(
  permissionId: string,
  note: string,
): Promise<PickupPermissionDto> {
  const reply = await pickups(`/permissions/${id(permissionId)}/revoke`, post({ note }));
  return (await reply.json()) as PickupPermissionDto;
}
