import { describe, expect, it } from "vitest";

import { destinationOptions, destinationValue, planOf, readDestination, unitKey } from "./plan";
import type { SetupUnit } from "./types";

const unit = (
  classId: string,
  sectionId: string | null,
  destination: SetupUnit["destination"],
): SetupUnit => ({
  classId,
  className: "Class 5",
  sectionId,
  sectionName: sectionId ? "A" : "",
  students: 10,
  destination,
});

describe("a destination as the value of a choice", () => {
  it("round-trips every kind", () => {
    for (const destination of [
      { kind: "repeat" },
      { kind: "graduate" },
      { kind: "move", classId: "c6", sectionId: "s6a" },
      { kind: "move", classId: "c6", sectionId: null },
    ] as const) {
      expect(readDestination(destinationValue(destination))).toEqual(destination);
    }
  });

  it("reads something unknown as staying put, which changes nobody", () => {
    expect(readDestination("")).toEqual({ kind: "repeat" });
    expect(readDestination("teleport|x|y")).toEqual({ kind: "repeat" });
    expect(readDestination("move||")).toEqual({ kind: "repeat" });
  });
});

describe("the places a group can be sent", () => {
  const options = destinationOptions([
    {
      id: "c5",
      name: "Class 5",
      sections: [
        { id: "a", name: "A", capacity: null },
        { id: "b", name: "B", capacity: 40 },
      ],
    },
    { id: "c6", name: "Class 6", sections: [] },
  ]);

  it("starts with staying and leaving, then every class and each of its sections", () => {
    expect(options.map((item) => item.label)).toEqual([
      "Stays where it is",
      "Graduates and leaves",
      "Class 5",
      "Class 5 · A",
      "Class 5 · B",
      "Class 6",
    ]);
  });

  it("has a different value for each, so a choice is never confused with another", () => {
    expect(new Set(options.map((item) => item.value)).size).toBe(options.length);
  });
});

describe("the plan asked of the server", () => {
  const units = [
    unit("c5", "a", { kind: "move", classId: "c6", sectionId: null }),
    unit("c5", null, { kind: "graduate" }),
  ];

  it("sends each group where it usually goes unless it was changed", () => {
    const plan = planOf("y2", units, {}, {});
    expect(plan.toYearId).toBe("y2");
    expect(plan.moves).toEqual([
      { classId: "c5", sectionId: "a", to: { kind: "move", classId: "c6", sectionId: null } },
      { classId: "c5", sectionId: null, to: { kind: "graduate" } },
    ]);
  });

  it("uses the choice made for a group, and lists the students set aside", () => {
    const plan = planOf(
      "y2",
      units,
      { [unitKey(units[0]!)]: { kind: "repeat" } },
      { s1: "leave", s2: "repeat" },
    );
    expect(plan.moves[0]?.to).toEqual({ kind: "repeat" });
    expect(plan.moves[1]?.to).toEqual({ kind: "graduate" });
    expect(plan.exceptions).toEqual([
      { studentId: "s1", action: "leave" },
      { studentId: "s2", action: "repeat" },
    ]);
  });

  it("keys a group by its class and section, an empty section included", () => {
    expect(unitKey({ classId: "c5", sectionId: "a" })).toBe("c5:a");
    expect(unitKey({ classId: "c5", sectionId: null })).toBe("c5:");
  });
});
