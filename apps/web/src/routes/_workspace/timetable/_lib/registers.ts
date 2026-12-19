import type { PlaceKey } from "./timetable-api";
import type { SchoolClass } from "@/lib/directory/classes";

/** One group of students with a timetable of its own, as a choice in a list. */
export interface Register extends PlaceKey {
  /** Identifies it in a list and an address: the class and section ids joined. */
  key: string;
  label: string;
}

export const registerKey = (key: PlaceKey): string => `${key.classId}:${key.sectionId ?? ""}`;

/** Every section, and every class that has none, in the order the classes are kept. */
export function registersOf(classes: readonly SchoolClass[]): Register[] {
  return classes.flatMap((item): Register[] =>
    item.sections.length === 0
      ? [
          {
            classId: item.id,
            sectionId: null,
            key: registerKey({ classId: item.id, sectionId: null }),
            label: item.name,
          },
        ]
      : item.sections.map((section) => ({
          classId: item.id,
          sectionId: section.id,
          key: registerKey({ classId: item.id, sectionId: section.id }),
          label: `${item.name} · ${section.name}`,
        })),
  );
}
