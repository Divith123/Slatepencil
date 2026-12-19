import { describe, expect, it } from "vitest";

import { registerKey, registersOf } from "./registers";
import { cellKey, placeName, timeRange } from "./types";
import type { SchoolClass } from "@/lib/directory/classes";

const klass = (id: string, name: string, sections: string[]): SchoolClass => ({
  id,
  name,
  stage: null,
  position: 0,
  studentCount: 0,
  feeCount: 0,
  sections: sections.map((section) => ({
    id: `${id}-${section}`,
    name: section,
    studentCount: 0,
    capacity: null,
    classTeacher: null,
  })),
});

describe("registersOf", () => {
  it("lists every section, and a class with none as one", () => {
    const list = registersOf([klass("c5", "Class 5", ["A", "B"]), klass("c6", "Class 6", [])]);
    expect(list.map((item) => item.label)).toEqual(["Class 5 · A", "Class 5 · B", "Class 6"]);
    expect(list.map((item) => item.sectionId)).toEqual(["c5-A", "c5-B", null]);
  });
  it("gives each a key that tells them apart", () => {
    const list = registersOf([klass("c5", "Class 5", ["A"]), klass("c6", "Class 6", [])]);
    expect(new Set(list.map((item) => item.key)).size).toBe(2);
    expect(registerKey({ classId: "c6", sectionId: null })).toBe("c6:");
  });
  it("is empty with no classes", () => {
    expect(registersOf([])).toEqual([]);
  });
});

describe("timetable labels", () => {
  it("names a place with or without a section", () => {
    expect(placeName({ className: "Class 5", sectionName: "A" })).toBe("Class 5 · A");
    expect(placeName({ className: "Class 6", sectionName: null })).toBe("Class 6");
  });
  it("writes a time range and a cell key", () => {
    expect(timeRange({ startTime: "08:00", endTime: "08:40" })).toBe("08:00 – 08:40");
    expect(cellKey("mon", "p1")).toBe("mon:p1");
  });
});
