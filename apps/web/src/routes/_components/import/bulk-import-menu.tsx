import { lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";
import { ImportOptionsButton } from "./import-options-button";
import { kindDefinition, templateRows, type ImportKind } from "./kinds/kinds";
import { downloadSheet, sheetBaseNameOf } from "./sheets/spreadsheet";

/**
 * The Options menu of a list that can be filled from a spreadsheet: import, and the template to
 * fill in, worded for what the list holds. Without `onImport`, a person who may not add anything
 * still gets the template.
 */
export function BulkImportMenu({ kind, onImport }: { kind: ImportKind; onImport?: () => void }) {
  const terms = useTerms();
  const definition = kindDefinition(kind, terms);
  return (
    <ImportOptionsButton
      many={lower(definition.noun.many)}
      onImport={onImport}
      onTemplate={(format) =>
        void downloadSheet(
          format,
          sheetBaseNameOf(definition.templateFile),
          templateRows(definition),
        )
      }
    />
  );
}
