import { useCallback, useMemo } from "react";

import {
  SpreadsheetImportPanel,
  type ImportField,
  type ImportRequest,
} from "@/routes/_components/import/spreadsheet-import-panel";
import { useTerms } from "@/lib/institution/terms-context";
import { STAFF_IMPORT_FIELDS } from "../../_lib/import/fields";
import { staffTemplateRows } from "../../_lib/import/template";
import { importStaff } from "../../_lib/staff-api";

/** The people who work here, as the panel names a row. */
const STAFF = { one: "Staff member", many: "Staff" };

/** Brings staff in from a spreadsheet. */
export function StaffImportPanel({
  onImported,
  onClose,
}: {
  onImported: () => void;
  onClose: () => void;
}) {
  const terms = useTerms();
  const fields = useMemo<ImportField[]>(() => [...STAFF_IMPORT_FIELDS], []);
  const send = useCallback(
    (rows: Record<string, string | number>[], options: ImportRequest) =>
      importStaff(rows, { dryRun: options.dryRun, repeat: options.repeat }),
    [],
  );

  return (
    <SpreadsheetImportPanel
      noun={STAFF}
      fields={fields}
      nameKeys={["fullName", "firstName"]}
      templateFile="staff-template.csv"
      template={() => staffTemplateRows(terms)}
      send={send}
      onImported={onImported}
      onClose={onClose}
    />
  );
}
