import { createHash } from "node:crypto";
import { canonicalExport, type ExportPayload } from "@/lib/domain/data-records";
import { afterEach, describe, expect, it, vi } from "vitest";

import { assertIntact, fileNameOf, sheetOf } from "./download";

function download(overrides: Partial<ExportPayload> = {}): ExportPayload {
  const columns = ["Name", "Fee (INR)"];
  const rows = [
    ["Asha Rao", 1500.5],
    ["Ravi Das", null],
    ["Zoë 田中", 0],
  ];
  return {
    dataset: "students",
    columns,
    rows,
    rowCount: rows.length,
    checksum: createHash("sha256").update(canonicalExport(columns, rows)).digest("hex"),
    exportedOn: "2026-10-18",
    exportId: "export-1",
    ...overrides,
  };
}

afterEach(() => vi.unstubAllGlobals());

describe("checking a download", () => {
  it("accepts what the server read, including numbers, blanks and non-Latin text", async () => {
    await expect(assertIntact(download())).resolves.toBeUndefined();
  });

  it("accepts it after the JSON round trip it makes over the network", async () => {
    const sent = JSON.parse(JSON.stringify(download())) as ExportPayload;
    await expect(assertIntact(sent)).resolves.toBeUndefined();
  });

  it("refuses a download with a row missing", async () => {
    const payload = download();
    payload.rows = payload.rows.slice(1);
    await expect(assertIntact(payload)).rejects.toThrow("did not arrive complete");
  });

  it("refuses a download where one value was changed", async () => {
    const payload = download();
    payload.rows = payload.rows.map((row, at) => (at === 0 ? ["Asha Rao", 1500] : row));
    await expect(assertIntact(payload)).rejects.toThrow("did not arrive complete");
  });

  it("refuses a download where the rows came in another order", async () => {
    const payload = download();
    payload.rows = payload.rows.toReversed();
    await expect(assertIntact(payload)).rejects.toThrow("did not arrive complete");
  });

  it("refuses a download whose headings changed", async () => {
    await expect(assertIntact({ ...download(), columns: ["Name", "Fee (USD)"] })).rejects.toThrow(
      "did not arrive complete",
    );
  });

  it("refuses a download whose count does not match its rows", async () => {
    await expect(assertIntact(download({ rowCount: 4 }))).rejects.toThrow(
      "did not arrive complete",
    );
  });

  it("refuses a download with another fingerprint", async () => {
    await expect(assertIntact(download({ checksum: "0".repeat(64) }))).rejects.toThrow(
      "did not arrive complete",
    );
  });

  it("refuses to save anything unchecked when the browser cannot check", async () => {
    vi.stubGlobal("crypto", {});
    await expect(assertIntact(download())).rejects.toThrow("secure connection");
  });
});

describe("the file", () => {
  it("is named for the list and the day", () => {
    expect(fileNameOf(download())).toBe("students-2026-10-18");
    expect(fileNameOf(download({ dataset: "fee-dues" }))).toBe("fee-dues-2026-10-18");
  });

  it("has the headings and rows as they came", () => {
    const payload = download();
    expect(sheetOf(payload)).toEqual({ headers: payload.columns, rows: payload.rows });
  });
});
