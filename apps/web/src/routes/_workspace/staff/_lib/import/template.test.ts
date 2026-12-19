import { describe, expect, it } from "vitest";

import { autoMap, hasColumn } from "@/routes/_components/import/sheets/mapping";
import { readSpreadsheet } from "@/routes/_components/import/sheets/spreadsheet";
import { termsFor } from "@/lib/institution/terms";
import { STAFF_IMPORT_FIELDS } from "./fields";
import { staffTemplateCsv } from "./template";

const csv = (text: string) => new File([text], "staff.csv", { type: "text/csv" });

const at = async (terms: Parameters<typeof termsFor>[0]) => {
  const sheet = await readSpreadsheet(csv(staffTemplateCsv(termsFor(terms))));
  const column = sheet.headers.indexOf("Type of work");
  return sheet.rows.map((row) => row[column]);
};

describe("the staff template", () => {
  it("reads back, with a row of examples and a second one", async () => {
    const sheet = await readSpreadsheet(csv(staffTemplateCsv(termsFor({}))));
    expect(sheet.headers[0]).toBe("First name");
    expect(sheet.rows).toHaveLength(2);
    expect(sheet.rows[0]?.[0]).toBe("Meera");
  });

  it("writes the type of work in the word the institution uses for who teaches", async () => {
    expect(await at({ type: "school", countryCode: "IN" })).toEqual(["Teacher", "Office staff"]);
    expect(await at({ type: "college", kind: "degree-college", countryCode: "IN" })).toEqual([
      "Lecturer",
      "Office staff",
    ]);
    expect(await at({ type: "training", kind: "skills", countryCode: "US" })).toEqual([
      "Trainer",
      "Office staff",
    ]);
  });

  it("is matched column for column by its own headings", async () => {
    const sheet = await readSpreadsheet(csv(staffTemplateCsv(termsFor({}))));
    const mapping = autoMap(sheet.headers, STAFF_IMPORT_FIELDS);
    const unmatched = sheet.headers.filter((_, index) => !Object.values(mapping).includes(index));
    expect(unmatched).toEqual([]);
    expect(hasColumn(mapping, ["fullName", "firstName"])).toBe(true);
  });
});

const map = (headers: string[]) => autoMap(headers, STAFF_IMPORT_FIELDS);

describe("matching a staff list's own headings", () => {
  it("understands the headings a payroll or HR sheet uses", () => {
    const mapping = map([
      "Emp ID",
      "Employee Name",
      "Designation",
      "Dept",
      "DOJ",
      "Mobile No",
      "Email ID",
      "Qualification",
    ]);
    expect(mapping.employeeId).toBe(0);
    expect(mapping.fullName).toBe(1);
    expect(mapping.designation).toBe(2);
    expect(mapping.department).toBe(3);
    expect(mapping.joinedOn).toBe(4);
    expect(mapping.phone).toBe(5);
    expect(mapping.email).toBe(6);
    expect(mapping.qualification).toBe(7);
  });

  it("tells the type of work from the status and the role", () => {
    const mapping = map(["Name", "Staff Type", "Status", "Role"]);
    expect(mapping.category).toBe(1);
    expect(mapping.status).toBe(2);
    expect(mapping.designation).toBe(3);
  });

  it("leaves unknown columns alone", () => {
    const mapping = map(["Favourite colour", "Blood group"]);
    expect(Object.values(mapping).every((column) => column === null)).toBe(true);
  });
});
