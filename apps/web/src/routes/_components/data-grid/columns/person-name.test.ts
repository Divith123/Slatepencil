import { describe, expect, it } from "vitest";

import { splitName } from "./person-name";

const asha = { firstName: "Asha", lastName: "Rao" };

describe("splitName", () => {
  it("splits two words into first and last", () => {
    expect(splitName("Meera Iyer", asha)).toEqual({ firstName: "Meera", lastName: "Iyer" });
  });

  it("keeps the surname that is still there, however many words it has", () => {
    const berg = { firstName: "Anna", lastName: "Van Der Berg" };
    expect(splitName("Anneliese Van Der Berg", berg)).toEqual({
      firstName: "Anneliese",
      lastName: "Van Der Berg",
    });
  });

  it("keeps the first name that is still there", () => {
    const mary = { firstName: "Mary Ann", lastName: "Smith" };
    expect(splitName("Mary Ann Jones", mary)).toEqual({ firstName: "Mary Ann", lastName: "Jones" });
  });

  it("gives a single word to the first name", () => {
    expect(splitName("Asha", asha)).toEqual({ firstName: "Asha", lastName: "" });
  });

  it("tidies stray spaces", () => {
    expect(splitName("  Meera    Iyer ", asha)).toEqual({ firstName: "Meera", lastName: "Iyer" });
  });

  it("falls back to the last word as the surname", () => {
    expect(splitName("Sri Venkata Rao", { firstName: "A", lastName: "B" })).toEqual({
      firstName: "Sri Venkata",
      lastName: "Rao",
    });
  });
});
