import { describe, expect, it } from "vitest";
import { readKind } from "./kinds.js";

describe("readKind", () => {
  it("keeps a kind that belongs to the type", () => {
    expect(readKind("college", "polytechnic")).toBe("polytechnic");
    expect(readKind("training", "sports-academy")).toBe("sports-academy");
    expect(readKind("university", "affiliating-university")).toBe("affiliating-university");
  });

  it("uses the usual kind when none is sent or it does not fit", () => {
    expect(readKind("school", undefined)).toBe("k12");
    expect(readKind("school", "")).toBe("k12");
    expect(readKind("school", "degree-college")).toBe("k12");
    expect(readKind("college", 7)).toBe("degree-college");
    expect(readKind("other", "anything")).toBe("other");
  });

  it("keeps no kind for a type that does not exist", () => {
    expect(readKind("", "k12")).toBe("");
    expect(readKind(undefined, "k12")).toBe("");
    expect(readKind("space academy", "k12")).toBe("");
  });
});
