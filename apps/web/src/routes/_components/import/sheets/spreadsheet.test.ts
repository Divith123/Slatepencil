import { describe, expect, it } from "vitest";
import { lineOf } from "./mapping";
import {
  csvText,
  guessHeaderRow,
  readSpreadsheet,
  readWorkbook,
  sheetFrom,
  SpreadsheetError,
} from "./spreadsheet";

const csv = (text: string, name = "students.csv") => new File([text], name, { type: "text/csv" });

describe("readSpreadsheet", () => {
  it("reads headings and rows, dropping blank lines and a byte order mark", async () => {
    const sheet = await readSpreadsheet(csv("\uFEFFName,Class\nAsha,5\n\n,\nRavi,6\n"));
    expect(sheet.headers).toEqual(["Name", "Class"]);
    expect(sheet.rows).toEqual([
      ["Asha", "5"],
      ["Ravi", "6"],
    ]);
  });

  it("keeps commas and line breaks inside quotes", async () => {
    const sheet = await readSpreadsheet(csv('Name,Address\n"Rao, Asha","12 Park Road\nPune"\n'));
    expect(sheet.rows[0]).toEqual(["Rao, Asha", "12 Park Road\nPune"]);
  });

  it("reads semicolon-separated files", async () => {
    const sheet = await readSpreadsheet(csv("Name;Class\nAsha;5\n"));
    expect(sheet.headers).toEqual(["Name", "Class"]);
  });

  it("explains what is wrong with a file", async () => {
    await expect(readSpreadsheet(csv(""))).rejects.toThrow(SpreadsheetError);
    await expect(readSpreadsheet(csv("Name,Class\n"))).rejects.toThrow("no rows");
    await expect(readSpreadsheet(csv("a", "students.xls"))).rejects.toThrow(".xlsx or .csv");
    await expect(readSpreadsheet(csv("a", "students.pdf"))).rejects.toThrow(
      "Choose a .csv or .xlsx",
    );
  });

  it("refuses more rows than one import takes", async () => {
    const rows = Array.from({ length: 2001 }, (_, index) => `Student ${index}`).join("\n");
    await expect(readSpreadsheet(csv(`Name\n${rows}`))).rejects.toThrow("up to 2000");
  });

  it("names what a row is when there are too many", async () => {
    const rows = Array.from({ length: 2001 }, (_, index) => `Row ${index}`).join("\n");
    await expect(readSpreadsheet(csv(`Name\n${rows}`), "staff")).rejects.toThrow(
      "That file has 2001 staff. Import up to 2000 at a time.",
    );
  });
});

describe("finding the headings", () => {
  it("takes the first row that has more than one cell filled", () => {
    expect(
      guessHeaderRow([
        ["Fee list 2026", ""],
        ["", ""],
        ["Name", "Amount"],
        ["Tuition", "1500"],
      ]),
    ).toBe(2);
  });

  it("takes the first row with anything when no row has two cells", () => {
    expect(guessHeaderRow([["", ""], ["Name"], ["Asha"]])).toBe(1);
  });

  it("is the top row of an empty table", () => {
    expect(guessHeaderRow([])).toBe(0);
    expect(guessHeaderRow([[""], [""]])).toBe(0);
  });
});

describe("a sheet from a table", () => {
  const table = [
    ["Fee list 2026", ""],
    ["", ""],
    ["Name", "Amount"],
    ["Tuition", "1500"],
    ["", ""],
    ["Bus", "700"],
  ];

  it("keeps each row's line in the file, so a message names the line the person sees", () => {
    const sheet = sheetFrom(table, 2);
    expect(sheet.headers).toEqual(["Name", "Amount"]);
    expect(sheet.rows).toEqual([
      ["Tuition", "1500"],
      ["Bus", "700"],
    ]);
    expect([lineOf(sheet, 0), lineOf(sheet, 1)]).toEqual([4, 6]);
  });

  it("starts the lines after whichever row is chosen as the headings", () => {
    const sheet = sheetFrom(table, 3);
    expect(sheet.headers).toEqual(["Tuition", "1500"]);
    expect(lineOf(sheet, 0)).toBe(6);
  });

  it("refuses headings with nothing under them", () => {
    expect(() => sheetFrom([["Name"], [""]], 0)).toThrow("headings but no rows");
    expect(() => sheetFrom([[""], ["x"]], 0)).toThrow("no rows");
    expect(() => sheetFrom([], 0)).toThrow("no rows");
  });
});

describe("readWorkbook", () => {
  it("gives a CSV file as one sheet with its blank lines kept", async () => {
    const book = await readWorkbook(csv("Name,Class\nAsha,5\n\nRavi,6\n"));
    expect(book.sheets).toHaveLength(1);
    expect(book.sheets[0]?.table.slice(0, 4)).toEqual([
      ["Name", "Class"],
      ["Asha", "5"],
      [""],
      ["Ravi", "6"],
    ]);
  });

  it("refuses a file of the wrong kind", async () => {
    await expect(readWorkbook(csv("a", "notes.pdf"))).rejects.toThrow("Choose a .csv or .xlsx");
  });

  it("leaves the number of rows to the caller, who knows how many are allowed", async () => {
    const rows = Array.from({ length: 2500 }, (_, index) => `Row ${index}`).join("\n");
    await expect(readWorkbook(csv(`Name\n${rows}`))).resolves.toBeDefined();
  });
});

const cell = (value: string, escapeFormulae?: boolean) =>
  csvText({ headers: ["Note"], rows: [[value]] }, { escapeFormulae }).split("\r\n")[1];

describe("csvText", () => {
  it("writes the file as it is unless asked to protect it", () => {
    expect(cell("=1+1")).toBe("=1+1");
    expect(cell("=1+1", false)).toBe("=1+1");
  });

  it.each([
    '=HYPERLINK("http://example.test")',
    "@SUM(A1)",
    "+cmd|' /C calc'!A0",
    "-2+3+cmd|' /C calc'!A0",
    "\tcmd",
    "+SUM(1,1)",
    "-A1",
  ])("puts a quote before %j so it stays text", (value) => {
    expect(csvText({ headers: ["Note"], rows: [[value]] }, { escapeFormulae: true })).toContain(
      `'${value.replace(/"/g, '""')}`,
    );
  });

  it.each([
    "Asha Rao",
    "+919876543210",
    "+91 (98765) 43210",
    "-5",
    "-12.50",
    "-",
    "1+1",
    "12/05/2010",
  ])("leaves %j alone", (value) => {
    expect(cell(value, true)).toBe(value);
  });

  it("does not touch numbers or empty cells", () => {
    const text = csvText(
      { headers: ["Amount", "Note"], rows: [[-1500, null]] },
      { escapeFormulae: true },
    );
    expect(text.split("\r\n")[1]).toBe("-1500,");
  });
});
