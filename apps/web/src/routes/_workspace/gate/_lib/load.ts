import { readFromApi } from "@/lib/api/read";
import type {
  AppointmentDto,
  GateEventDto,
  GateTodayDto,
  PickupPermissionDto,
  ReleaseDto,
  VisitDto,
} from "@/lib/domain/gate";

const FIRST_PAGE = 100;

const EMPTY_TODAY: GateTodayDto = {
  day: "",
  inside: 0,
  overstayed: 0,
  expectedToday: 0,
  childrenOut: 0,
  openHolds: 0,
  barredAttempts: 0,
};

/** The gate's figures for today, drawn on the server so the board is there at once. */
export const loadToday = () =>
  readFromApi<GateTodayDto>(
    "/v1/gate/today",
    (payload) => payload as unknown as GateTodayDto,
    EMPTY_TODAY,
  );

/** Who is inside now. */
export const loadVisits = () =>
  readFromApi<{ visits: VisitDto[]; total: number }>(
    `/v1/gate/visits?limit=${FIRST_PAGE}`,
    (payload) => ({
      visits: (payload.visits as VisitDto[]) ?? [],
      total: Number(payload.total) || 0,
    }),
    { visits: [], total: 0 },
  );

/** The visits planned for today. */
export const loadAppointments = () =>
  readFromApi<{ day: string; appointments: AppointmentDto[] }>(
    "/v1/gate/appointments",
    (payload) => ({
      day: String(payload.day ?? ""),
      appointments: (payload.appointments as AppointmentDto[]) ?? [],
    }),
    { day: "", appointments: [] },
  );

/** The holds waiting for a supervisor, oldest first. */
export const loadHolds = () =>
  readFromApi<ReleaseDto[]>(
    "/v1/gate/releases?show=open",
    (payload) => (payload.releases as ReleaseDto[]) ?? [],
    [],
  );

/** Everything that happened at the gate today. */
export const loadHandovers = () =>
  readFromApi<ReleaseDto[]>(
    "/v1/gate/releases?show=today",
    (payload) => (payload.releases as ReleaseDto[]) ?? [],
    [],
  );

export const loadLog = () =>
  readFromApi<{ events: GateEventDto[]; total: number }>(
    "/v1/gate/log?limit=50",
    (payload) => ({
      events: (payload.events as GateEventDto[]) ?? [],
      total: Number(payload.total) || 0,
    }),
    { events: [], total: 0 },
  );

/** Who may, and who may not, collect each child. */
export const loadPermissions = () =>
  readFromApi<{ permissions: PickupPermissionDto[]; total: number }>(
    `/v1/pickups/permissions?limit=${FIRST_PAGE}`,
    (payload) => ({
      permissions: (payload.permissions as PickupPermissionDto[]) ?? [],
      total: Number(payload.total) || 0,
    }),
    { permissions: [], total: 0 },
  );
