import { describe, expect, it } from "vitest";

import { sortRows } from "./local-sort";

interface Person {
  name: string;
  age: number | null;
}

const people: Person[] = [
  { name: "bea", age: 31 },
  { name: "Asha", age: null },
  { name: "Cy", age: 9 },
  { name: "asha", age: 31 },
];
const values = { name: (p: Person) => p.name, age: (p: Person) => p.age };
const names = (rows: Person[]) => rows.map((p) => p.name).join();

describe("sortRows", () => {
  it("sorts text without regard to case, and keeps ties in their order", () => {
    expect(names(sortRows(people, "name", values))).toBe("Asha,asha,bea,Cy");
  });

  it("sorts the other way round with a leading minus", () => {
    expect(names(sortRows(people, "-name", values))).toBe("Cy,bea,Asha,asha");
  });

  it("sorts numbers as numbers, not as text", () => {
    expect(sortRows(people, "age", values).map((p) => p.age)).toEqual([9, 31, 31, null]);
  });

  it("puts empty values last whichever way it goes", () => {
    expect(sortRows(people, "-age", values).map((p) => p.age)).toEqual([31, 31, 9, null]);
  });

  it("reads digits inside text as numbers", () => {
    const rows = [{ name: "Class 10" }, { name: "Class 2" }, { name: "Class 1" }];
    const read = { name: (r: { name: string }) => r.name };
    expect(sortRows(rows, "name", read).map((r) => r.name)).toEqual([
      "Class 1",
      "Class 2",
      "Class 10",
    ]);
  });

  it("leaves the list as it was for a key it does not know, and never changes the input", () => {
    const before = [...people];
    expect(names(sortRows(people, "nope", values))).toBe(names(people));
    expect(names(sortRows(people, "", values))).toBe(names(people));
    expect(people).toEqual(before);
  });
});
