import type {
  ExportCatalogueEntry,
  ExportLogEntry,
  ImportLogEntry,
  RestoreCheckEntry,
} from "@/lib/domain/data-records";

import { readFromApi } from "@/lib/api/read";

export const loadCatalogue = () =>
  readFromApi<ExportCatalogueEntry[]>(
    "/v1/data-records/exports/datasets",
    (payload) => (payload.datasets as ExportCatalogueEntry[]) ?? [],
    [],
  );

export const loadHistory = () =>
  readFromApi<ExportLogEntry[]>(
    "/v1/data-records/exports",
    (payload) => (payload.exports as ExportLogEntry[]) ?? [],
    [],
  );

export const loadImports = () =>
  readFromApi<ImportLogEntry[]>(
    "/v1/data-records/imports",
    (payload) => (payload.imports as ImportLogEntry[]) ?? [],
    [],
  );

export const loadRestoreChecks = () =>
  readFromApi<RestoreCheckEntry[]>(
    "/v1/data-records/restore-checks",
    (payload) => (payload.checks as RestoreCheckEntry[]) ?? [],
    [],
  );
