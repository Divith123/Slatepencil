import { describe, expect, it } from "vitest";

import { termsFor } from "@/lib/institution/terms";
import { kindDefinition, templateRows, type ImportKind } from "./kinds";
import { autoMap, hasColumn } from "../sheets/mapping";
import { csvText, readSpreadsheet } from "../sheets/spreadsheet";

const KINDS: ImportKind[] = [
  "classes",
  "subjects",
  "guardians",
  "fees",
  "dues",
  "enquiries",
  "members",
  "books",
  "transport",
];
const INSTITUTIONS = [
  { type: "school", countryCode: "IN" },
  { type: "school", countryCode: "US" },
  { type: "school", countryCode: "GB" },
  { type: "college", kind: "degree-college", countryCode: "IN" },
  { type: "university", countryCode: "GB" },
  { type: "training", kind: "skills", countryCode: "US" },
  { type: "other", countryCode: "AU" },
] as const;

const has = (institution: (typeof INSTITUTIONS)[number]) =>
  kindDefinition("classes", termsFor(institution)).fields.some((item) => item.key === "stage");
const label = (institution: (typeof INSTITUTIONS)[number]) =>
  kindDefinition("dues", termsFor(institution)).fields[0]?.label;
const csv = (text: string) => new File([text], "template.csv", { type: "text/csv" });

describe.each(KINDS)("the %s import", (kind) => {
  it.each(INSTITUTIONS)("is set up the same way for %j", async (institution) => {
    const terms = termsFor(institution);
    const definition = kindDefinition(kind, terms);

    const keys = definition.fields.map((item) => item.key);
    expect(new Set(keys).size, "each column is for one detail").toBe(keys.length);
    expect(definition.nameKeys.every((key) => keys.includes(key))).toBe(true);
    expect(definition.path).toMatch(/^[a-z]+$/);
    expect(definition.noun.one).not.toBe("");
    expect(definition.intro.length).toBeGreaterThan(20);

    // The template it offers must be understood by the screen that reads it back.
    const sheet = await readSpreadsheet(csv(csvText(templateRows(definition))));
    expect(sheet.rows).toHaveLength(2);
    const mapping = autoMap(sheet.headers, definition.fields);
    expect(hasColumn(mapping, definition.nameKeys)).toBe(true);
    for (const [at, heading] of sheet.headers.entries()) {
      const owner = definition.fields.find((item) => item.label === heading);
      expect(owner && mapping[owner.key], `"${heading}" maps back to its own column`).toBe(at);
    }
  });
});

describe("the words", () => {
  it("ask a college for programmes and a school for classes", () => {
    const college = kindDefinition(
      "classes",
      termsFor({ type: "college", kind: "degree-college", countryCode: "IN" }),
    );
    const school = kindDefinition("classes", termsFor({ type: "school", countryCode: "IN" }));
    expect(college.noun.many).toBe("Programmes");
    expect(school.noun.many).toBe("Classes");
    expect(college.fields[0]?.label).toBe("Programme name");
    expect(school.fields[0]?.label).toBe("Class name");
  });

  it("ask only schooling stages for a stage", () => {
    expect(has({ type: "school", countryCode: "IN" })).toBe(true);
    expect(has({ type: "college", kind: "degree-college", countryCode: "IN" })).toBe(false);
    expect(has({ type: "training", kind: "skills", countryCode: "US" })).toBe(false);
  });

  it("name the register number as the institution does", () => {
    expect(label({ type: "school", countryCode: "IN" })).toMatch(/admission/i);
    expect(label({ type: "university", countryCode: "GB" })).not.toMatch(/admission/i);
  });

  it("send enquiries to the applicants route", () => {
    expect(kindDefinition("enquiries", termsFor({})).path).toBe("applicants");
  });
});

describe("matching a real-world file", () => {
  it("finds the fee columns in a typical export", () => {
    const definition = kindDefinition("fees", termsFor({ type: "school", countryCode: "IN" }));
    const mapping = autoMap(["Fee Head", "Amt", "Class", "Last Date"], definition.fields);
    expect(mapping.name).toBe(0);
    expect(mapping.className).toBe(2);
    expect(mapping.dueDate).toBe(3);
  });

  it("finds opening-balance columns from an accounts export", () => {
    const definition = kindDefinition("dues", termsFor({ type: "school", countryCode: "IN" }));
    const mapping = autoMap(["Adm No", "Outstanding", "Due Date"], definition.fields);
    expect(mapping.admissionNumber).toBe(0);
    expect(mapping.amount).toBe(1);
    expect(mapping.dueDate).toBe(2);
  });
});
