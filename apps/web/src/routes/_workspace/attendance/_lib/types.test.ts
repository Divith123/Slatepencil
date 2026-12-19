import { describe, expect, it } from "vitest";

import { progressOf, registerName } from "./types";

describe("progressOf", () => {
  it("tells empty, untouched, part taken and done apart", () => {
    expect(progressOf({ students: 0, marked: 0 })).toBe("empty");
    expect(progressOf({ students: 13, marked: 0 })).toBe("none");
    expect(progressOf({ students: 13, marked: 6 })).toBe("partial");
    expect(progressOf({ students: 13, marked: 13 })).toBe("done");
  });
});

describe("registerName", () => {
  it("joins class and section", () => {
    expect(registerName({ className: "Class 5", sectionName: "A" })).toBe("Class 5 · A");
    expect(registerName({ className: "Class 5", sectionName: null })).toBe("Class 5");
  });
});
