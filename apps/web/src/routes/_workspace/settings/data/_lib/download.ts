import {
  canonicalExport,
  type ExportPayload,
  type RestoreCheckEntry,
} from "@/lib/domain/data-records";

import { callApi, readFailure } from "@/lib/api/client";
import type { SheetFile } from "@/routes/_components/import/sheets/spreadsheet";

/** Asks the API for a whole list. The API reads it, checks it and logs the download before it answers. */
export async function requestExport(dataset: string): Promise<ExportPayload> {
  const response = await callApi(`/v1/data-records/exports/${encodeURIComponent(dataset)}`, {
    method: "POST",
  });
  if (!response.ok) throw await readFailure(response, "The download did not work. Try again.");
  return (await response.json()) as ExportPayload;
}

/** Asks the API to rehearse bringing a list back. Nothing is saved but the result of the check. */
export async function requestRestoreCheck(dataset: string): Promise<RestoreCheckEntry> {
  const response = await callApi(`/v1/data-records/restore-checks/${encodeURIComponent(dataset)}`, {
    method: "POST",
  });
  if (!response.ok) throw await readFailure(response, "The check did not run. Try again.");
  return (await response.json()) as RestoreCheckEntry;
}

async function sha256Hex(text: string): Promise<string> {
  const digest = await crypto.subtle.digest("SHA-256", new TextEncoder().encode(text));
  return Array.from(new Uint8Array(digest), (byte) => byte.toString(16).padStart(2, "0")).join("");
}

/**
 * Confirms what arrived is what the server read: as many rows as it counted, and the same
 * fingerprint. Anything else is refused so a damaged file is never saved as if it were complete.
 */
export async function assertIntact(payload: ExportPayload): Promise<void> {
  if (!globalThis.crypto?.subtle) {
    throw new Error(
      "This page cannot check the download here. Open Slatepencil over a secure connection.",
    );
  }
  const intact =
    payload.rows.length === payload.rowCount &&
    (await sha256Hex(canonicalExport(payload.columns, payload.rows))) === payload.checksum;
  if (!intact) {
    throw new Error("The download did not arrive complete, so it was not saved. Try again.");
  }
}

export const sheetOf = (payload: ExportPayload): SheetFile => ({
  headers: payload.columns,
  rows: payload.rows,
});

/** `students-2026-10-18`, which sorts by list and then by day. */
export const fileNameOf = (payload: ExportPayload): string =>
  `${payload.dataset}-${payload.exportedOn}`;
