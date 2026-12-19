import { describe, expect, it } from "vitest";
import { EMPTY_REGISTRATION, registrationProblems, sanitizeRegistration } from "./registration.js";

describe("sanitizeRegistration, for what the server keeps", () => {
  it("keeps valid answers", () => {
    expect(
      sanitizeRegistration({
        governmentId: " 29010100101 ",
        levels: ["primary", "upper-secondary"],
        creditSystem: "ects",
        termSystem: "semester",
      }),
    ).toEqual({
      governmentId: "29010100101",
      levels: ["primary", "upper-secondary"],
      creditSystem: "ects",
      termSystem: "semester",
    });
  });

  it("drops anything it does not know, without failing", () => {
    expect(
      sanitizeRegistration({
        governmentId: "<script>",
        levels: ["primary", "astronaut", 7, "primary"],
        creditSystem: "gold-stars",
        termSystem: "fortnight",
      }),
    ).toEqual({ governmentId: "", levels: ["primary"], creditSystem: "", termSystem: "" });
  });

  it("returns nothing for something that is not an object", () => {
    for (const value of [undefined, null, "x", 5, []]) {
      expect(sanitizeRegistration(value)).toEqual(EMPTY_REGISTRATION);
    }
  });

  it("refuses a registry number that is too long or starts with a separator", () => {
    expect(sanitizeRegistration({ governmentId: "1".repeat(41) }).governmentId).toBe("");
    expect(sanitizeRegistration({ governmentId: "-123" }).governmentId).toBe("");
    expect(sanitizeRegistration({ governmentId: "C-12345" }).governmentId).toBe("C-12345");
    expect(sanitizeRegistration({ governmentId: "201912345A" }).governmentId).toBe("201912345A");
  });

  it("never hands back the same list it was given", () => {
    const levels = ["primary"];
    const read = sanitizeRegistration({ levels });
    read.levels.push("master");
    expect(levels).toEqual(["primary"]);
  });
});

describe("registrationProblems", () => {
  it("says nothing when all is well or nothing was sent", () => {
    expect(registrationProblems(undefined)).toEqual([]);
    expect(registrationProblems({ governmentId: "" })).toEqual([]);
    expect(registrationProblems({ governmentId: "C-12345" })).toEqual([]);
  });

  it("names a registry number that cannot be kept", () => {
    expect(registrationProblems({ governmentId: "bad;id" })).toHaveLength(1);
  });
});
