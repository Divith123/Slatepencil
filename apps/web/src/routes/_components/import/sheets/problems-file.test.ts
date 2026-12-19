import Papa from "papaparse";
import { describe, expect, it } from "vitest";

import type { Sheet } from "./mapping";
import { problemsCsv } from "./problems-file";

const sheet: Sheet = {
  headers: ["Name", "Amount", "Class"],
  rows: [
    ["Tuition", "1,500", "Class 5"],
    ["Bus", "free", "Class 6"],
    ["Lab, advanced", "100", "Class 99"],
  ],
};
const read = (text: string) => Papa.parse<string[]>(text).data;

describe("the file of problems", () => {
  it("puts what to fix first and the row as it was after it", () => {
    const table = read(problemsCsv(sheet, [{ line: 3, message: "Amount is not a number." }]));
    expect(table[0]).toEqual(["What to fix", "Name", "Amount", "Class"]);
    expect(table[1]).toEqual(["Amount is not a number.", "Bus", "free", "Class 6"]);
  });

  it("finds each row by its line, counting the headings as line 1", () => {
    const table = read(
      problemsCsv(sheet, [
        { line: 4, message: "x" },
        { line: 2, message: "y" },
      ]),
    );
    expect(table.slice(1).map((row) => row[1])).toEqual(["Lab, advanced", "Tuition"]);
  });

  it("keeps cells with commas whole", () => {
    expect(read(problemsCsv(sheet, [{ line: 4, message: "m" }]))[1]?.[1]).toBe("Lab, advanced");
  });

  it("keeps a problem about no row in particular, with empty cells", () => {
    const table = read(problemsCsv(sheet, [{ line: 0, message: "Too many sections." }]));
    expect(table[1]).toEqual(["Too many sections.", "", "", ""]);
  });

  it("copes with a line the file does not have", () => {
    expect(read(problemsCsv(sheet, [{ line: 99, message: "m" }]))[1]).toEqual(["m", "", "", ""]);
  });

  it("is just the headings when nothing is wrong", () => {
    expect(read(problemsCsv(sheet, []))[0]).toEqual(["What to fix", "Name", "Amount", "Class"]);
  });
});
