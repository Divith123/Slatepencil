import { readFromApi } from "@/lib/api/read";
import { type Route, type Vehicle } from "./types";

/** The routes, drawn on the server so the map is there at once. */
export const loadRoutes = () =>
  readFromApi<Route[]>("/v1/transport/routes", (payload) => (payload.routes as Route[]) ?? [], []);

/** The fleet, drawn on the server so the garage is there at once. */
export const loadVehicles = () =>
  readFromApi<Vehicle[]>(
    "/v1/transport/vehicles",
    (payload) => (payload.vehicles as Vehicle[]) ?? [],
    [],
  );
