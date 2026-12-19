import { readFromApi } from "@/lib/api/read";
import type { BuildingDto, LeaveDto, RollCallDto, StayDto } from "@/lib/domain/hostel";

const FIRST_PAGE = 100;

/** The buildings with their rooms and beds, drawn on the server so the hostel is there at once. */
export const loadBuildings = () =>
  readFromApi<BuildingDto[]>(
    "/v1/hostel/buildings",
    (payload) => (payload.buildings as BuildingDto[]) ?? [],
    [],
  );

/** Who sleeps where now. */
export const loadStays = () =>
  readFromApi<{ stays: StayDto[]; total: number }>(
    `/v1/hostel/allocations?limit=${FIRST_PAGE}`,
    (payload) => ({
      stays: (payload.stays as StayDto[]) ?? [],
      total: Number(payload.total) || 0,
    }),
    { stays: [], total: 0 },
  );

/** Tonight's roll. */
export const loadRollCall = () =>
  readFromApi<RollCallDto | null>(
    "/v1/hostel/roll-call",
    (payload) => payload as unknown as RollCallDto,
    null,
  );

/** The leaves that wait for a decision come first. */
export const loadLeaves = () =>
  readFromApi<{ leaves: LeaveDto[]; total: number }>(
    `/v1/hostel/leaves?limit=${FIRST_PAGE}`,
    (payload) => ({
      leaves: (payload.leaves as LeaveDto[]) ?? [],
      total: Number(payload.total) || 0,
    }),
    { leaves: [], total: 0 },
  );
