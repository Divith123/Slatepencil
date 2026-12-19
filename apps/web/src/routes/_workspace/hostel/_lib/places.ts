import type { BuildingDto } from "@/lib/domain/hostel";

export interface FreeBed {
  id: string;
  label: string;
}

/** The name of a place in the hostel as people say it: "North, room 101, bed 2". */
const placeName = (building: string, room: string, bed: string): string =>
  `${building}, room ${room}, bed ${bed}`;

/**
 * The beds that can be given out now, each named by where it is: active, in an active room of an
 * active building, with nobody in it. `except` leaves out the bed someone is moving from.
 */
export function freeBeds(buildings: readonly BuildingDto[], except?: string): FreeBed[] {
  return buildings
    .filter((building) => building.active)
    .flatMap((building) =>
      building.rooms
        .filter((room) => room.active)
        .flatMap((room) =>
          room.beds
            .filter((bed) => bed.active && bed.occupant === null && bed.id !== except)
            .map((bed) => ({ id: bed.id, label: placeName(building.name, room.label, bed.label) })),
        ),
    );
}

/** `YYYY-MM-DD` as a short day for a table: "5 Nov 2026". */
export function shortDay(day: string): string {
  const parsed = new Date(`${day}T00:00:00Z`);
  if (Number.isNaN(parsed.getTime())) return day;
  return parsed.toLocaleDateString("en-GB", {
    day: "numeric",
    month: "short",
    year: "numeric",
    timeZone: "UTC",
  });
}
