import { useCallback, useMemo } from "react";

import { counted } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";
import { sendImport } from "./import-api";
import { kindDefinition, templateRows, type ImportKind } from "./kinds/kinds";
import {
  SpreadsheetImportPanel,
  type ImportReport,
  type ImportRequest,
} from "./spreadsheet-import-panel";

/** The line under the counts for a file of classes: how many classes and how many sections. */
function classFacts(terms: ReturnType<typeof useTerms>) {
  return (report: ImportReport): string | null => {
    if (report.classesToAdd === undefined || report.sectionsToAdd === undefined) return null;
    if (report.classesToAdd === 0 && report.sectionsToAdd === 0) return null;
    return `This adds ${counted(report.classesToAdd, terms.group)} and ${counted(report.sectionsToAdd, terms.section)}.`;
  };
}

/**
 * Brings in anything the institution sets up by hand, from a spreadsheet: its classes, subjects,
 * fees, opening balances, more guardians, enquiries, or the people to invite. What each takes, what
 * it needs first and what the template shows all come from the kind and the institution's own words.
 */
export function BulkImportPanel({
  kind,
  onImported,
  onClose,
}: {
  kind: ImportKind;
  onImported: () => void;
  onClose: () => void;
}) {
  const terms = useTerms();
  const definition = useMemo(() => kindDefinition(kind, terms), [kind, terms]);
  const send = useCallback(
    (rows: Record<string, string | number>[], options: ImportRequest) =>
      sendImport(definition.path, rows, options),
    [definition.path],
  );

  return (
    <SpreadsheetImportPanel
      noun={definition.noun}
      fields={definition.fields}
      nameKeys={definition.nameKeys}
      templateFile={definition.templateFile}
      template={() => templateRows(definition)}
      send={send}
      intro={definition.intro}
      maxRows={definition.maxRows}
      facts={kind === "classes" ? classFacts(terms) : undefined}
      onImported={onImported}
      onClose={onClose}
    />
  );
}
