import { describe, expect, it } from "vitest";
import { termsFor } from "@/lib/institution";
import {
  CERTIFICATE_KINDS,
  CERTIFICATE_KIND_IDS,
  CODE_ALPHABET,
  certificateNumber,
  fieldsIn,
  fillCertificate,
  fingerprintOf,
  formatCode,
  longDate,
  missingFields,
  readCode,
  startingTemplate,
  unknownFields,
} from "./certificates.js";

describe("certificate wording", () => {
  it("finds the fields it uses, once each, and the names that are not fields", () => {
    const text = "{{name}} of {{ group }}, {{name}} again, {{nmae}} and {{ shoeSize }}";
    expect(fieldsIn(text)).toEqual(["name", "group"]);
    expect(unknownFields(text)).toEqual(["nmae", "shoeSize"]);
  });

  it("fills its fields and drops a paragraph an empty optional field leaves behind", () => {
    const text = "This is {{name}}, of {{group}}.\n\n{{remarks}}\n\nSigned.";
    expect(fillCertificate(text, { name: "Asha Rao", group: "Class 6 · A" })).toBe(
      "This is Asha Rao, of Class 6 · A.\n\nSigned.",
    );
    expect(fillCertificate(text, { name: "Asha", group: "6", remarks: "Excellent" })).toBe(
      "This is Asha, of 6.\n\nExcellent\n\nSigned.",
    );
  });

  it("names what a certificate still needs, but never an optional field", () => {
    const text = "{{name}}, born {{dateOfBirth}}. {{remarks}}";
    expect(missingFields(text, { name: "Asha", dateOfBirth: " " })).toEqual(["dateOfBirth"]);
    expect(missingFields(text, { name: "Asha", dateOfBirth: "1 May 2014" })).toEqual([]);
  });

  it("starts every kind in the institution's own words, with only known fields", () => {
    const college = termsFor({ type: "college", kind: "degree-college", countryCode: "IN" });
    for (const kind of CERTIFICATE_KIND_IDS) {
      const { title, body } = startingTemplate(kind, college);
      expect(unknownFields(body)).toEqual([]);
      expect(fieldsIn(body)).toContain("name");
      expect(`${title} ${body}`).not.toMatch(/\{(?!\{)[^{}]*\}(?!\})/);
      expect(CERTIFICATE_KINDS[kind].prefix).toMatch(/^[A-Z]{2,3}$/);
    }
    const school = startingTemplate("enrolment", termsFor({ type: "school" }));
    expect(school.body).toContain("is a student of {{institution}}");
  });
});

describe("certificate numbers and codes", () => {
  it("number by prefix and year", () => {
    expect(certificateNumber("TC", 2026, 7)).toBe("TC-2026-0007");
    expect(certificateNumber("ENR", 2027, 12345)).toBe("ENR-2027-12345");
  });

  it("read a code however it was typed, and refuse what cannot be one", () => {
    const code = "7KQ2M9XD0A1B3C4E";
    expect(formatCode(code)).toBe("7KQ2-M9XD-0A1B-3C4E");
    expect(readCode("7kq2-m9xd-oa1b-3c4e")).toBe(code);
    expect(readCode(" 7KQ2 M9XD 0AlB 3C4E ")).toBe(code);
    expect(readCode("7KQ2-M9XD-0A1B")).toBeNull();
    expect(readCode("7KQ2-M9XD-0A1B-3C4U")).toBeNull();
    expect(CODE_ALPHABET).toHaveLength(32);
  });

  it("print the start of a hash in groups to compare by eye", () => {
    expect(fingerprintOf("3f2a9c1b77d04e15aa")).toBe("3F2A 9C1B 77D0 4E15");
  });

  it("write a day out the same way whatever the date setting", () => {
    expect(longDate("2026-10-27")).toBe("27 October 2026");
    expect(longDate("2026-01-05T10:00:00.000Z")).toBe("5 January 2026");
    expect(longDate("")).toBe("");
  });
});
