import { describe, expect, it } from "vitest";
import { EXPORT_DATASETS, MAX_EXPORT_ROWS, canonicalExport } from "./data-records.js";

describe("canonicalExport", () => {
  it("writes the same text for the same table, whatever made it", () => {
    const columns = ["Name", "Fee (INR)"];
    const rows = [
      ["Asha", 1500.5],
      ["Ravi", null],
    ];
    const copy = JSON.parse(JSON.stringify(rows)) as typeof rows;
    expect(canonicalExport(columns, rows)).toBe(canonicalExport([...columns], copy));
    expect(canonicalExport(columns, rows)).toBe(
      '{"columns":["Name","Fee (INR)"],"rows":[["Asha",1500.5],["Ravi",null]]}',
    );
  });

  it("changes when a heading, a value or the order of rows changes", () => {
    const base = canonicalExport(["A"], [["x"], ["y"]]);
    expect(canonicalExport(["B"], [["x"], ["y"]])).not.toBe(base);
    expect(canonicalExport(["A"], [["x"], ["z"]])).not.toBe(base);
    expect(canonicalExport(["A"], [["y"], ["x"]])).not.toBe(base);
    expect(canonicalExport(["A"], [["x"]])).not.toBe(base);
  });

  it("keeps text that looks like a number apart from the number", () => {
    expect(canonicalExport(["A"], [["007"]])).not.toBe(canonicalExport(["A"], [[7]]));
  });
});

describe("the lists", () => {
  it("name each list once", () => {
    expect(new Set(EXPORT_DATASETS).size).toBe(EXPORT_DATASETS.length);
  });

  it("allow a long list, but not an unbounded one", () => {
    expect(MAX_EXPORT_ROWS).toBeGreaterThanOrEqual(10_000);
    expect(Number.isFinite(MAX_EXPORT_ROWS)).toBe(true);
  });
});
