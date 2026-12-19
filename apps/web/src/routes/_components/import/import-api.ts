import { apiArea } from "@/lib/api/client";
import type { ImportReport, ImportRequest } from "./spreadsheet-import-panel";

const send = apiArea("/v1/import", "The file could not be imported. Try again.");

/** Checks a spreadsheet's rows against what the school already has, or adds them when `dryRun` is off. */
export async function sendImport(
  path: string,
  rows: Record<string, string | number>[],
  options: ImportRequest,
): Promise<ImportReport> {
  const response = await send(`/${path}`, {
    method: "POST",
    body: JSON.stringify({ rows, dryRun: options.dryRun, repeat: options.repeat }),
  });
  return (await response.json()) as ImportReport;
}
