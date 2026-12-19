import { describe, expect, it } from "vitest";
import {
  autoMap as autoMapFields,
  buildRows as buildRowsFor,
  hasColumn,
} from "@/routes/_components/import/sheets/mapping";
import { IMPORT_FIELDS } from "./fields";

const autoMap = (headers: readonly string[]) => autoMapFields(headers, IMPORT_FIELDS);
const buildRows = (
  sheet: Parameters<typeof buildRowsFor>[0],
  mapping: Parameters<typeof buildRowsFor>[1],
) => buildRowsFor(sheet, mapping, IMPORT_FIELDS);
const hasName = (mapping: Parameters<typeof hasColumn>[0]) =>
  hasColumn(mapping, ["fullName", "firstName"]);

describe("autoMap", () => {
  it("matches the headings people use", () => {
    const mapping = autoMap([
      "S.No",
      "Student Name",
      "Adm. No",
      "Gender",
      "D.O.B",
      "Class",
      "Sec",
      "Father's Name",
      "Mobile No",
      "E-mail",
    ]);
    expect(mapping.fullName).toBe(1);
    expect(mapping.admissionNumber).toBe(2);
    expect(mapping.gender).toBe(3);
    expect(mapping.dateOfBirth).toBe(4);
    expect(mapping.className).toBe(5);
    expect(mapping.sectionName).toBe(6);
    expect(mapping.guardianName).toBe(7);
    expect(mapping.guardianPhone).toBe(8);
    expect(mapping.guardianEmail).toBe(9);
  });

  it("maps split names and uses a column once", () => {
    const mapping = autoMap(["First Name", "Last Name", "Name"]);
    expect(mapping.firstName).toBe(0);
    expect(mapping.lastName).toBe(1);
    expect(mapping.fullName).toBe(2);
  });

  it("leaves unknown columns alone", () => {
    const mapping = autoMap(["Favourite colour", "Blood group"]);
    expect(Object.values(mapping).every((column) => column === null)).toBe(true);
    expect(hasName(mapping)).toBe(false);
  });

  it("is not thrown by case, spacing or punctuation", () => {
    expect(autoMap(["  ADMISSION   NUMBER "]).admissionNumber).toBe(0);
    expect(autoMap(["Date_of_Birth"]).dateOfBirth).toBe(0);
  });
});

describe("buildRows", () => {
  const sheet = {
    headers: ["Name", "Class", "Phone"],
    rows: [
      ["Asha Rao", " 5 ", "98765 43210"],
      ["Ravi Shah", "", ""],
    ],
  };

  it("reads each field from its column and numbers the lines from 2", () => {
    const rows = buildRows(sheet, autoMap(sheet.headers));
    expect(rows[0]).toEqual({
      line: 2,
      fullName: "Asha Rao",
      className: "5",
      guardianPhone: "98765 43210",
    });
    expect(rows[1]).toEqual({ line: 3, fullName: "Ravi Shah" });
  });

  it("skips fields with no column", () => {
    const rows = buildRows(sheet, { ...autoMap(sheet.headers), guardianPhone: null });
    expect(rows[0]).not.toHaveProperty("guardianPhone");
  });
});

describe("autoMap in other institutions' words", () => {
  it("understands a college's headings", () => {
    const mapping = autoMap(["Name", "Roll No", "Programme", "Year group", "Date of Enrolment"]);
    expect(mapping.fullName).toBe(0);
    expect(mapping.admissionNumber).toBe(1);
    expect(mapping.className).toBe(2);
    expect(mapping.admissionDate).toBe(4);
  });

  it("understands a coaching centre's headings", () => {
    const mapping = autoMap(["Student", "Enrolment Number", "Course", "Batch"]);
    expect(mapping.fullName).toBe(0);
    expect(mapping.admissionNumber).toBe(1);
    expect(mapping.className).toBe(2);
    expect(mapping.sectionName).toBe(3);
  });
});
