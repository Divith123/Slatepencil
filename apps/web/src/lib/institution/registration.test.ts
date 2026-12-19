import { describe, expect, it } from "vitest";

import { termsFor } from "./terms.js";
import {
  CREDIT_SYSTEMS,
  EMPTY_REGISTRATION,
  TERM_SYSTEMS,
  affiliationWords,
  defaultCreditSystem,
  defaultTermSystem,
  effectiveRegistration,
  governmentIdRule,
  levelsFor,
  readRegistration,
  usesCredits,
  validateRegistration,
} from "./registration.js";

const check = (type: "school" | "college", country: string, id: string) =>
  validateRegistration({ ...EMPTY_REGISTRATION, governmentId: id }, type, country);

describe("the government's own number", () => {
  it("is named for the country and the type", () => {
    expect(governmentIdRule("school", "IN")?.label).toBe("UDISE+ code");
    expect(governmentIdRule("college", "IN")?.label).toBe("AISHE code");
    expect(governmentIdRule("university", "IN")?.label).toBe("AISHE code");
    expect(governmentIdRule("school", "GB")?.label).toBe("DfE URN");
    expect(governmentIdRule("university", "GB")?.label).toBe("UKPRN");
    expect(governmentIdRule("university", "US")?.label).toBe("IPEDS UnitID");
    expect(governmentIdRule("school", "US")?.label).toBe("NCES school ID");
    expect(governmentIdRule("training", "AU")?.label).toBe("CRICOS provider code");
  });

  it("is a UEN in Singapore whatever the type, and not asked of a place of no particular type", () => {
    expect(governmentIdRule("school", "SG")?.label).toBe("UEN");
    expect(governmentIdRule("training", "sg")?.label).toBe("UEN");
    expect(governmentIdRule("other", "SG")).toBeNull();
    expect(governmentIdRule("other", "IN")).toBeNull();
    expect(governmentIdRule(null, "IN")).toBeNull();
  });

  it("is not asked where there is no such registry known, rather than guessing one", () => {
    expect(governmentIdRule("school", "FR")).toBeNull();
    expect(governmentIdRule("training", "IN")).toBeNull();
    expect(governmentIdRule("school", "")).toBeNull();
  });

  it("is checked against the shape the registry uses", () => {
    expect(check("school", "IN", "29010100101")).toEqual({});
    expect(check("school", "IN", "2901010010")).toHaveProperty("governmentId");
    expect(check("school", "IN", "2901010010a")).toHaveProperty("governmentId");
    expect(check("college", "IN", "C-12345")).toEqual({});
    expect(check("college", "IN", "c-12345")).toEqual({});
    expect(check("college", "IN", "12345")).toHaveProperty("governmentId");
    expect(check("school", "GB", "100000")).toEqual({});
    expect(check("school", "GB", "10000")).toHaveProperty("governmentId");
  });

  it("is optional: empty is fine, and a place with no rule accepts anything", () => {
    expect(validateRegistration(EMPTY_REGISTRATION, "school", "IN")).toEqual({});
    expect(
      validateRegistration({ ...EMPTY_REGISTRATION, governmentId: "whatever" }, "school", "FR"),
    ).toEqual({});
  });
});

describe("levels and credits", () => {
  it("offers a school the early and school years, and a university the degrees", () => {
    expect(levelsFor("school").map((level) => level.id)).toEqual([
      "early",
      "primary",
      "lower-secondary",
      "upper-secondary",
    ]);
    expect(levelsFor("university").map((level) => level.id)).toContain("doctoral");
    expect(levelsFor("school").map((level) => level.id)).not.toContain("doctoral");
    expect(levelsFor("other")).toEqual([]);
  });

  it("asks about credits only of colleges and universities", () => {
    expect(usesCredits("university")).toBe(true);
    expect(usesCredits("college")).toBe(true);
    expect(usesCredits("school")).toBe(false);
    expect(usesCredits("training")).toBe(false);
    expect(usesCredits("other")).toBe(false);
  });
});

describe("how courses are usually weighed", () => {
  it("is credit hours in North America, ECTS in Europe and credits elsewhere", () => {
    expect(defaultCreditSystem("university", "US")).toBe("credit-hours");
    expect(defaultCreditSystem("college", "ca")).toBe("credit-hours");
    expect(defaultCreditSystem("university", "DE")).toBe("ects");
    expect(defaultCreditSystem("university", "GB")).toBe("credits");
    expect(defaultCreditSystem("college", "IN")).toBe("credits");
    expect(defaultCreditSystem("university", "")).toBe("credits");
  });

  it("is not asked of a school, a training provider or something else", () => {
    for (const type of ["school", "training", "other", null] as const) {
      expect(defaultCreditSystem(type, "IN")).toBe("");
    }
  });

  it("only ever suggests a way the product knows", () => {
    const known = CREDIT_SYSTEMS.map((item) => item.id);
    for (const country of ["US", "CA", "DE", "GB", "IN", "SG", ""]) {
      expect(known).toContain(defaultCreditSystem("university", country));
    }
  });
});

describe("how the year is divided", () => {
  it("is usually terms for a school, semesters for a college, modules for a training provider", () => {
    expect(defaultTermSystem("school", "IN")).toBe("term");
    expect(defaultTermSystem("school", "GB")).toBe("term");
    expect(defaultTermSystem("school", "US")).toBe("semester");
    expect(defaultTermSystem("college", "IN")).toBe("semester");
    expect(defaultTermSystem("university", "GB")).toBe("term");
    expect(defaultTermSystem("university", "US")).toBe("semester");
    expect(defaultTermSystem("training", "IN")).toBe("module");
    expect(defaultTermSystem("other", "IN")).toBe("annual");
    expect(defaultTermSystem(null, "")).toBe("annual");
  });

  it("only ever suggests a way the product knows", () => {
    const known = TERM_SYSTEMS.map((item) => item.id);
    for (const type of ["school", "college", "university", "training", "other"] as const) {
      for (const country of ["IN", "GB", "US", "SG", "AU", "FR", ""]) {
        expect(known).toContain(defaultTermSystem(type, country));
      }
    }
  });
});

const fee = (type: string, countryCode: string, termSystem?: string, kind?: string) =>
  termsFor({ type, countryCode, termSystem, kind }).feeExample;

describe("what the fee example says", () => {
  it("follows the way the institution divides its year", () => {
    expect(fee("college", "IN", "semester")).toBe("Tuition – Semester 1");
    expect(fee("school", "US", "trimester")).toBe("Tuition – Trimester 1");
    expect(fee("school", "US", "quarter")).toBe("Tuition – Quarter 1");
    expect(fee("school", "IN", "term")).toBe("Tuition – Term 1");
    expect(fee("university", "GB", "term")).toBe("Tuition – Autumn term");
    expect(fee("school", "IN", "annual")).toBe("Tuition – Annual fee");
  });

  it("keeps the usual example for no answer, a training provider's courses, or something unknown", () => {
    expect(fee("school", "IN")).toBe("Tuition – Term 1");
    expect(fee("school", "IN", "fortnight")).toBe("Tuition – Term 1");
    expect(fee("training", "IN", "module", "language")).toBe("Course fee – Instalment 1");
    expect(fee("training", "IN", "annual", "language")).toBe("Course fee – Instalment 1");
  });
});

describe("what is kept", () => {
  it("drops what does not apply to the type, and fills the usual way of dividing the year", () => {
    const kept = effectiveRegistration(
      {
        governmentId: " 29010100101 ",
        levels: ["primary", "doctoral"],
        creditSystem: "ects",
        termSystem: "",
      },
      "school",
      "IN",
    );
    expect(kept).toEqual({
      governmentId: "29010100101",
      levels: ["primary"],
      creditSystem: "",
      termSystem: "term",
    });
  });

  it("keeps what a university chose, and uses the usual credits where nothing, or nonsense, was chosen", () => {
    expect(
      effectiveRegistration({ ...EMPTY_REGISTRATION, creditSystem: "ects" }, "university", "GB")
        .creditSystem,
    ).toBe("ects");
    expect(
      effectiveRegistration({ ...EMPTY_REGISTRATION, creditSystem: "none" }, "college", "IN")
        .creditSystem,
    ).toBe("none");
    expect(effectiveRegistration(EMPTY_REGISTRATION, "college", "IN").creditSystem).toBe("credits");
    expect(
      effectiveRegistration({ ...EMPTY_REGISTRATION, creditSystem: "made-up" }, "college", "US")
        .creditSystem,
    ).toBe("credit-hours");
  });

  it("drops a government number where none is asked for", () => {
    expect(
      effectiveRegistration({ ...EMPTY_REGISTRATION, governmentId: "123" }, "other", "IN")
        .governmentId,
    ).toBe("");
  });

  it("never offers a credit choice the product does not know", () => {
    const known = CREDIT_SYSTEMS.map((item) => item.id);
    expect(known).toContain(
      effectiveRegistration(EMPTY_REGISTRATION, "university", "US").creditSystem,
    );
  });

  it("reads a saved record defensively", () => {
    expect(readRegistration(null)).toEqual(EMPTY_REGISTRATION);
    expect(readRegistration("text")).toEqual(EMPTY_REGISTRATION);
    expect(readRegistration({ governmentId: 5, levels: "x", termSystem: null })).toEqual(
      EMPTY_REGISTRATION,
    );
    expect(
      readRegistration({
        governmentId: "A",
        levels: ["primary", 3],
        creditSystem: "ects",
        termSystem: "term",
      }),
    ).toEqual({ governmentId: "A", levels: ["primary"], creditSystem: "ects", termSystem: "term" });
  });
});

describe("the words for a board or affiliation", () => {
  it("are a board for a school and a regulator for a university", () => {
    expect(affiliationWords("school").board.label).toBe("Board it follows");
    expect(affiliationWords("university").board.label).toBe("Regulator or accreditor");
    expect(affiliationWords("training").board.label).toBe("Accredited by");
    expect(affiliationWords("other").board.label).toBe("Registered with");
    expect(affiliationWords(null).number.label).toBe("Registration reference");
  });
});
