import { EXPORT_DATASETS, IMPORT_KINDS, type RestoreCheckEntry } from "@/lib/domain/data-records";
import { describe, expect, it } from "vitest";

import { termsFor } from "@/lib/institution/terms";
import { describeImports, describeLists, LIST_GROUPS, LIST_LOOKS, restoreVerdict } from "./lists";

const school = termsFor({ type: "school", kind: "k12", countryCode: "IN" });
const training = termsFor({ type: "training", kind: "language", countryCode: "IN" });

describe("the lists on the page", () => {
  it("shows every list that can be downloaded exactly once", () => {
    const shown = LIST_GROUPS.flatMap((group) => group.datasets);
    expect(shown.toSorted()).toEqual([...EXPORT_DATASETS].toSorted());
  });

  it("gives every list its own icon and colour", () => {
    const icons = EXPORT_DATASETS.map((dataset) => LIST_LOOKS[dataset].icon);
    expect(new Set(icons).size).toBe(EXPORT_DATASETS.length);
    const colours = EXPORT_DATASETS.map((dataset) => LIST_LOOKS[dataset].color);
    expect(new Set(colours).size).toBe(EXPORT_DATASETS.length);
  });

  it("names each list in the institution's own words", () => {
    expect(describeLists(school).students.name).toBe("Students");
    expect(describeLists(training).students.name).toBe("Learners");
    expect(describeLists(training).classes.name).toBe("Courses and batches");
    expect(describeLists(training)["fee-structure"].summary).toContain("course");
  });

  it("calls everyone on the staff list staff, whatever the institution calls its teachers", () => {
    expect(describeLists(school).staff.name).toBe("Staff");
    expect(describeLists(training).staff.name).toBe("Staff");
  });

  it("says what is in every file, in plain words with no dashes", () => {
    for (const terms of [school, training]) {
      for (const dataset of EXPORT_DATASETS) {
        const { name, summary } = describeLists(terms)[dataset];
        expect(name).not.toBe("");
        expect(summary.length).toBeGreaterThan(20);
        expect(`${name} ${summary}`).not.toMatch(/[–—]/);
      }
    }
  });
});

describe("the import log", () => {
  it("names every kind of import, in the institution's own words", () => {
    const names = describeImports(training);
    expect(Object.keys(names).toSorted()).toEqual([...IMPORT_KINDS].toSorted());
    expect(names.students).toBe("Learners");
  });
});

const check = (found: Partial<RestoreCheckEntry>): RestoreCheckEntry => ({
  id: "c",
  dataset: "students",
  rowCount: 12,
  wouldAdd: 0,
  wouldRefuse: 0,
  passed: true,
  findings: [],
  checksum: "x",
  byName: "Asha",
  on: "2026-10-23",
  time: "14:05",
  ...found,
});

describe("what a restore check says", () => {
  it("says the list would come back whole when it passed", () => {
    expect(restoreVerdict(check({}))).toBe("Every one of the 12 rows would come back as it is.");
  });

  it("says what would be doubled and what lost when it did not", () => {
    expect(restoreVerdict(check({ passed: false, wouldAdd: 3, wouldRefuse: 1 }))).toBe(
      "Brought back from a download, 3 rows would be added a second time and 1 row would be left out.",
    );
    expect(restoreVerdict(check({ passed: false, wouldAdd: 1 }))).toBe(
      "Brought back from a download, 1 row would be added a second time.",
    );
  });
});
