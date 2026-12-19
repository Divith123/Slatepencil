import { apiArea } from "@/lib/api/client";
import type {
  BuildingDto,
  CandidateDto,
  LeaveDecision,
  LeaveDto,
  LeaveStatus,
  NightRowDto,
  RollCallDto,
  RollMark,
  StayDto,
} from "@/lib/domain/hostel";

const send = apiArea("/v1/hostel", "The hostel could not be reached.");

const json = (body: unknown): RequestInit => ({ method: "POST", body: JSON.stringify(body) });
const patch = (body: unknown): RequestInit => ({ method: "PATCH", body: JSON.stringify(body) });
const id = encodeURIComponent;

export interface BuildingPayload {
  name?: string;
  code?: string;
  wardenName?: string;
  wardenPhone?: string;
  active?: boolean;
}

export async function fetchBuildings(signal?: AbortSignal): Promise<BuildingDto[]> {
  const reply = await send("/buildings", signal && { signal });
  return ((await reply.json()) as { buildings: BuildingDto[] }).buildings;
}

export async function createBuilding(payload: BuildingPayload): Promise<BuildingDto> {
  return (await (await send("/buildings", json(payload))).json()) as BuildingDto;
}

export async function updateBuilding(
  buildingId: string,
  payload: BuildingPayload,
): Promise<BuildingDto> {
  return (await (await send(`/buildings/${id(buildingId)}`, patch(payload))).json()) as BuildingDto;
}

export async function deleteBuilding(buildingId: string): Promise<void> {
  await send("/buildings/delete", json({ id: buildingId }));
}

export async function createRoom(payload: {
  buildingId: string;
  label: string;
  floor?: number;
  beds?: number;
}): Promise<BuildingDto> {
  return (await (await send("/rooms", json(payload))).json()) as BuildingDto;
}

export async function updateRoom(
  roomId: string,
  payload: { label?: string; floor?: number; active?: boolean },
): Promise<BuildingDto> {
  return (await (await send(`/rooms/${id(roomId)}`, patch(payload))).json()) as BuildingDto;
}

export async function deleteRoom(roomId: string): Promise<void> {
  await send("/rooms/delete", json({ id: roomId }));
}

export async function createBed(payload: { roomId: string; label: string }): Promise<BuildingDto> {
  return (await (await send("/beds", json(payload))).json()) as BuildingDto;
}

export async function updateBed(
  bedId: string,
  payload: { label?: string; active?: boolean },
): Promise<BuildingDto> {
  return (await (await send(`/beds/${id(bedId)}`, patch(payload))).json()) as BuildingDto;
}

export async function deleteBed(bedId: string): Promise<void> {
  await send("/beds/delete", json({ id: bedId }));
}

export interface StaysPage {
  stays: StayDto[];
  total: number;
}

export async function fetchStays(
  query: { q?: string; buildingId?: string; studentId?: string; show?: "current" | "all" },
  offset: number,
  limit: number,
  signal?: AbortSignal,
): Promise<StaysPage> {
  const params = new URLSearchParams({ limit: String(limit), offset: String(offset) });
  if (query.q) params.set("q", query.q);
  if (query.buildingId) params.set("buildingId", query.buildingId);
  if (query.studentId) params.set("studentId", query.studentId);
  if (query.show) params.set("show", query.show);
  const reply = await send(`/allocations?${params}`, signal && { signal });
  return (await reply.json()) as StaysPage;
}

export async function fetchCandidates(q: string, signal?: AbortSignal): Promise<CandidateDto[]> {
  const reply = await send(`/candidates?${new URLSearchParams({ q: q.trim() })}`, { signal });
  return ((await reply.json()) as { candidates: CandidateDto[] }).candidates;
}

export async function checkIn(payload: { studentId: string; bedId: string }): Promise<StayDto> {
  return (await (await send("/allocations", json(payload))).json()) as StayDto;
}

export async function moveResident(stayId: string, bedId: string): Promise<StayDto> {
  return (await (await send(`/allocations/${id(stayId)}/move`, json({ bedId }))).json()) as StayDto;
}

export async function checkOut(stayId: string): Promise<StayDto> {
  return (await (await send(`/allocations/${id(stayId)}/end`, json({}))).json()) as StayDto;
}

export async function fetchRollCall(buildingId: string | null): Promise<RollCallDto> {
  const query = buildingId ? `?${new URLSearchParams({ buildingId })}` : "";
  return (await (await send(`/roll-call${query}`)).json()) as RollCallDto;
}

export async function markResident(studentId: string, status: RollMark): Promise<NightRowDto> {
  return (await (await send("/roll-call", json({ studentId, status }))).json()) as NightRowDto;
}

export interface LeavesPage {
  leaves: LeaveDto[];
  total: number;
}

export async function fetchLeaves(
  query: { status?: LeaveStatus },
  offset: number,
  limit: number,
  signal?: AbortSignal,
): Promise<LeavesPage> {
  const params = new URLSearchParams({ limit: String(limit), offset: String(offset) });
  if (query.status) params.set("status", query.status);
  const reply = await send(`/leaves?${params}`, signal && { signal });
  return (await reply.json()) as LeavesPage;
}

export async function requestLeave(payload: {
  studentId: string;
  leavesOn: string;
  returnsOn: string;
  reason?: string;
  collectedBy?: string;
}): Promise<LeaveDto> {
  return (await (await send("/leaves", json(payload))).json()) as LeaveDto;
}

export async function decideLeave(
  leaveId: string,
  decision: LeaveDecision,
  note?: string,
): Promise<LeaveDto> {
  const reply = await send(`/leaves/${id(leaveId)}/decision`, json({ decision, note }));
  return (await reply.json()) as LeaveDto;
}

export async function cancelLeave(leaveId: string): Promise<LeaveDto> {
  return (await (await send(`/leaves/${id(leaveId)}/cancel`, json({}))).json()) as LeaveDto;
}
