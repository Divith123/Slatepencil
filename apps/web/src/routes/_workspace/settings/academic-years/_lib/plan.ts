import type { Destination, RolloverPlan, RolloverSetup, SetupUnit } from "./types";

export type Exceptions = Readonly<Record<string, "repeat" | "leave">>;

export const unitKey = (unit: Pick<SetupUnit, "classId" | "sectionId">): string =>
  `${unit.classId}:${unit.sectionId ?? ""}`;

/** A destination as the value of a choice in a list. */
export const destinationValue = (destination: Destination): string =>
  destination.kind === "move"
    ? `move|${destination.classId}|${destination.sectionId ?? ""}`
    : destination.kind;

export function readDestination(value: string): Destination {
  if (value === "graduate") return { kind: "graduate" };
  const [kind, classId, sectionId] = value.split("|");
  if (kind === "move" && classId) return { kind: "move", classId, sectionId: sectionId || null };
  return { kind: "repeat" };
}

/** The places a group can be sent: staying, leaving, and every class with or without each of its sections. */
export function destinationOptions(
  classes: RolloverSetup["classes"],
): { value: string; label: string }[] {
  return [
    { value: "repeat", label: "Stays where it is" },
    { value: "graduate", label: "Graduates and leaves" },
    ...classes.flatMap((group) => [
      { value: `move|${group.id}|`, label: group.name },
      ...group.sections.map((section) => ({
        value: `move|${group.id}|${section.id}`,
        label: `${group.name} · ${section.name}`,
      })),
    ]),
  ];
}

/** What is asked of the server: where each group goes, and the students set aside. */
export function planOf(
  toYearId: string,
  units: readonly SetupUnit[],
  moves: Readonly<Record<string, Destination>>,
  exceptions: Exceptions,
): RolloverPlan {
  return {
    toYearId,
    moves: units.map((unit) => ({
      classId: unit.classId,
      sectionId: unit.sectionId,
      to: moves[unitKey(unit)] ?? unit.destination,
    })),
    exceptions: Object.entries(exceptions).map(([studentId, action]) => ({ studentId, action })),
  };
}
