import { useCallback, useMemo } from "react";

import {
  SpreadsheetImportPanel,
  type ImportChoice,
  type ImportField,
  type ImportRequest,
} from "@/routes/_components/import/spreadsheet-import-panel";
import { lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";
import { IMPORT_FIELDS, fieldLabel } from "../../_lib/import/fields";
import { templateRows } from "../../_lib/import/template";
import { importStudents } from "../../_lib/students-api";

/** Brings students in from a spreadsheet, in the institution's own words. */
export function ImportPanel({
  hasClasses,
  onImported,
  onClose,
}: {
  hasClasses: boolean;
  onImported: () => void;
  onClose: () => void;
}) {
  const terms = useTerms();
  const fields = useMemo<ImportField[]>(
    () =>
      IMPORT_FIELDS.map((field) => ({
        key: field.key,
        synonyms: field.synonyms,
        label: fieldLabel(field, terms),
      })),
    [terms],
  );
  const send = useCallback(
    (rows: Record<string, string | number>[], options: ImportRequest & { choice: boolean }) =>
      importStudents(rows, {
        createMissingClasses: options.choice,
        dryRun: options.dryRun,
        repeat: options.repeat,
      }),
    [],
  );
  // An institution with no groups yet will want them made from the file.
  const choice = useMemo<ImportChoice>(
    () => ({
      title: `Create ${lower(terms.group.many)} and ${lower(terms.section.many)} that are missing`,
      ariaLabel: `Create missing ${lower(terms.group.many)} and ${lower(terms.section.many)}`,
      defaultOn: !hasClasses,
      madeLabel: `${terms.group.many} created`,
      hint: (report) =>
        report && (report.classesToCreate?.length ?? 0) > 0
          ? `New: ${report.classesToCreate?.join(", ")}`
          : `${terms.person.many} in a ${lower(terms.group.one)} that is not set up yet are left out otherwise.`,
    }),
    [terms, hasClasses],
  );

  return (
    <SpreadsheetImportPanel
      noun={terms.person}
      fields={fields}
      nameKeys={["fullName", "firstName"]}
      templateFile="students-template.csv"
      template={() => templateRows(terms)}
      send={send}
      choice={choice}
      onImported={onImported}
      onClose={onClose}
    />
  );
}
