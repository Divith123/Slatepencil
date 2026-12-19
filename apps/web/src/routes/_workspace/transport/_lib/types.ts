/** One bus, van or car the institution runs. */
export interface Vehicle {
  id: string;
  name: string;
  registrationNumber: string;
  capacity: number;
  driverName: string;
  driverPhone: string;
  /** A second adult on board. */
  attendantName: string;
  /** Carries someone who cannot climb steps: a lift or a ramp. */
  accessible: boolean;
  /** True for an institution that carries children, where an attendant is expected. */
  attendantRequired: boolean;
  active: boolean;
}

/** One place a bus stops, with the times it is expected there. */
export interface Stop {
  id: string;
  name: string;
  position: number;
  pickupTime: string | null;
  dropTime: string | null;
}

/** One road the bus runs, with its vehicle, stops and how many sit on it. */
export interface Route {
  id: string;
  name: string;
  code: string;
  vehicleId: string | null;
  vehicleName: string | null;
  /** Seats the vehicle has; null while the route has none. */
  capacity: number | null;
  monthlyFee: number;
  active: boolean;
  stops: Stop[];
  studentCount: number;
}

/** A student with a seat on a route. */
export interface Allocation {
  id: string;
  routeId: string;
  routeName: string;
  studentId: string;
  studentName: string;
  admissionNumber: string;
  className: string;
  stopId: string | null;
  stopName: string | null;
}

/** Where a rider is on one trip. `waiting` means nobody has recorded them yet. */
export type RiderState = "waiting" | "boarded" | "alighted" | "absent";

export type TripDirection = "pickup" | "drop";

/** One rider on today's trip. */
export interface Rider {
  studentId: string;
  studentName: string;
  admissionNumber: string;
  className: string;
  stopName: string | null;
  state: RiderState;
  boardedAt: string | null;
  alightedAt: string | null;
}

/** The roll of one route on one trip, today. */
export interface Roster {
  routeId: string;
  routeName: string;
  day: string;
  direction: TripDirection;
  riders: Rider[];
  /** Boarded and not yet marked off. */
  onBoard: number;
  /** Nobody has recorded them yet. */
  waiting: number;
}
