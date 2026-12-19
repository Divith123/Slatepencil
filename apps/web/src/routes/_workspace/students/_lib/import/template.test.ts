import { describe, expect, it } from "vitest";

import { readSpreadsheet } from "@/routes/_components/import/sheets/spreadsheet";
import { termsFor } from "@/lib/institution/terms";
import { templateCsv } from "./template";

const csv = (text: string) => new File([text], "students.csv", { type: "text/csv" });

const NOW = new Date("2026-10-10T12:00:00Z");

/** The first example row of a template, by column heading. */
async function firstRow(terms: Parameters<typeof termsFor>[0]) {
  const sheet = await readSpreadsheet(csv(templateCsv(termsFor(terms), NOW)));
  const row = sheet.rows[0] ?? [];
  return (heading: string) => row[sheet.headers.indexOf(heading)];
}

describe("the students template", () => {
  it("reads back the template it offers", async () => {
    const sheet = await readSpreadsheet(csv(templateCsv(termsFor({}))));
    expect(sheet.headers[0]).toBe("First name");
    expect(sheet.rows).toHaveLength(2);
    expect(sheet.rows[0]?.[0]).toBe("Asha");
  });

  it("heads the template in the institution's own words", async () => {
    const college = await readSpreadsheet(
      csv(templateCsv(termsFor({ type: "college", kind: "degree-college", countryCode: "IN" }))),
    );
    expect(college.headers).toContain("Roll no.");
    expect(college.headers).toContain("Programme");
    expect(college.headers).toContain("Section");
    const coaching = await readSpreadsheet(
      csv(templateCsv(termsFor({ type: "training", kind: "coaching", countryCode: "IN" }))),
    );
    expect(coaching.headers).toContain("Enrolment no.");
    expect(coaching.headers).toContain("Course");
    expect(coaching.headers).toContain("Batch");
  });
});

describe("the template's example rows look like the institution's own people", () => {
  it("shows a school child in a class, born about ten years ago", async () => {
    const at = await firstRow({ type: "school", countryCode: "IN" });
    expect(at("Class")).toBe("Class 5");
    expect(at("Section")).toBe("A");
    expect(at("Date of birth")).toBe("17/09/2016");
  });

  it("says grade in the United States and year in England", async () => {
    expect((await firstRow({ type: "school", countryCode: "US" }))("Grade")).toBe("Grade 5");
    expect((await firstRow({ type: "school", countryCode: "GB" }))("Year")).toBe("Year 5");
  });

  it("shows a little one in nursery, born four years ago", async () => {
    const at = await firstRow({ type: "school", kind: "preschool", countryCode: "US" });
    expect(at("Class")).toBe("Nursery");
    expect(at("Date of birth")).toBe("17/09/2022");
  });

  it("shows a young adult on a programme at a college, not a child in a class", async () => {
    const at = await firstRow({ type: "college", kind: "degree-college", countryCode: "IN" });
    expect(at("Programme")).toBe("B.Com");
    expect(at("Section")).toBe("Year 1");
    expect(at("Date of birth")).toBe("17/09/2007");
  });

  it("spells a degree the way the country does", async () => {
    expect(
      (await firstRow({ type: "university", kind: "university", countryCode: "GB" }))("Programme"),
    ).toBe("BSc Physics");
    expect(
      (await firstRow({ type: "university", kind: "university", countryCode: "US" }))("Program"),
    ).toBe("B.S. Biology");
  });

  it("shows a course and a batch for a coaching centre, and an adult learner for a skills institute", async () => {
    const coaching = await firstRow({ type: "training", kind: "coaching", countryCode: "IN" });
    expect(coaching("Course")).toBe("JEE preparation");
    expect(coaching("Batch")).toBe("Morning");
    expect(coaching("Date of birth")).toBe("17/09/2009");
    const skills = await firstRow({ type: "training", kind: "skills", countryCode: "US" });
    expect(skills("Course")).toBe("Web development");
    expect(skills("Date of birth")).toBe("17/09/1998");
  });

  it("has an example for every kind, and a sensible age", async () => {
    for (const [type, kind] of [
      ["school", "k12"],
      ["school", "primary"],
      ["college", "polytechnic"],
      ["college", "community-college"],
      ["college", "junior-college"],
      ["university", "open-university"],
      ["training", "language"],
      ["training", "arts-academy"],
      ["training", "sports-academy"],
      ["other", "other"],
    ] as const) {
      const terms = termsFor({ type, kind, countryCode: "IN" });
      expect(terms.groupSample, `${type}/${kind}`).not.toBe("");
      expect(terms.typicalAge, `${type}/${kind}`).toBeGreaterThan(2);
      expect(terms.typicalAge, `${type}/${kind}`).toBeLessThan(60);
    }
  });

  it("gives the second example row the same kind of person, with a different section where there is one", async () => {
    const sheet = await readSpreadsheet(
      csv(templateCsv(termsFor({ type: "school", countryCode: "IN" }), NOW)),
    );
    const section = sheet.headers.indexOf("Section");
    expect(sheet.rows.map((row) => row[section])).toEqual(["A", "B"]);
  });
});
