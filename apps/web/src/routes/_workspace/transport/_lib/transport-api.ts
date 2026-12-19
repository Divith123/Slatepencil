import { apiArea } from "@/lib/api/client";
import {
  type Allocation,
  type RiderState,
  type Roster,
  type Route,
  type TripDirection,
  type Vehicle,
} from "./types";

const send = apiArea("/v1/transport", "Transport could not be reached.");

export interface RoutePayload {
  name?: string;
  code?: string;
  vehicleId?: string | null;
  monthlyFee?: number;
  active?: boolean;
  stops?: { id?: string; name: string; pickupTime?: string | null; dropTime?: string | null }[];
}

export interface VehiclePayload {
  name?: string;
  registrationNumber?: string;
  capacity?: number;
  driverName?: string;
  driverPhone?: string;
  attendantName?: string;
  accessible?: boolean;
  active?: boolean;
}

export async function fetchVehicles(signal?: AbortSignal): Promise<Vehicle[]> {
  return ((await (await send("/vehicles", signal && { signal })).json()) as { vehicles: Vehicle[] })
    .vehicles;
}

export async function createVehicle(payload: VehiclePayload): Promise<Vehicle> {
  return (await (
    await send("/vehicles", { method: "POST", body: JSON.stringify(payload) })
  ).json()) as Vehicle;
}

export async function updateVehicle(id: string, payload: VehiclePayload): Promise<Vehicle> {
  return (await (
    await send(`/vehicles/${encodeURIComponent(id)}`, {
      method: "PATCH",
      body: JSON.stringify(payload),
    })
  ).json()) as Vehicle;
}

export async function deleteVehicle(id: string): Promise<void> {
  await send("/vehicles/delete", { method: "POST", body: JSON.stringify({ id }) });
}

export async function fetchRoutes(signal?: AbortSignal): Promise<Route[]> {
  return ((await (await send("/routes", signal && { signal })).json()) as { routes: Route[] })
    .routes;
}

export async function createRoute(payload: RoutePayload): Promise<Route> {
  return (await (
    await send("/routes", { method: "POST", body: JSON.stringify(payload) })
  ).json()) as Route;
}

export async function updateRoute(id: string, payload: RoutePayload): Promise<Route> {
  return (await (
    await send(`/routes/${encodeURIComponent(id)}`, {
      method: "PATCH",
      body: JSON.stringify(payload),
    })
  ).json()) as Route;
}

export async function deleteRoute(id: string): Promise<void> {
  await send("/routes/delete", { method: "POST", body: JSON.stringify({ id }) });
}

interface AllocationsPage {
  allocations: Allocation[];
  total: number;
}

export async function fetchAllocations(query: {
  limit?: number;
  offset?: number;
  routeId?: string;
  studentId?: string;
}): Promise<AllocationsPage> {
  const params = new URLSearchParams();
  if (query.limit !== undefined) params.set("limit", String(query.limit));
  if (query.offset !== undefined) params.set("offset", String(query.offset));
  if (query.routeId) params.set("routeId", query.routeId);
  if (query.studentId) params.set("studentId", query.studentId);
  const suffix = params.size > 0 ? `?${params}` : "";
  return (await (await send(`/allocations${suffix}`)).json()) as AllocationsPage;
}

export async function detachStudent(id: string): Promise<void> {
  await send(`/allocations/${encodeURIComponent(id)}/detach`, { method: "POST" });
}

export async function fetchRoster(routeId: string, direction: TripDirection): Promise<Roster> {
  return (await (
    await send(`/routes/${encodeURIComponent(routeId)}/roster?direction=${direction}`)
  ).json()) as Roster;
}

export async function markRider(
  routeId: string,
  studentId: string,
  direction: TripDirection,
  status: Exclude<RiderState, "waiting">,
): Promise<Roster> {
  return (await (
    await send(`/routes/${encodeURIComponent(routeId)}/roster`, {
      method: "POST",
      body: JSON.stringify({ studentId, direction, status }),
    })
  ).json()) as Roster;
}

export type { Route, Vehicle };
