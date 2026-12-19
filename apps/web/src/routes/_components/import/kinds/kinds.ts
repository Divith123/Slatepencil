import { type Terms } from "@/lib/institution/terms";
import type { SheetFile } from "../sheets/spreadsheet";
import type { ImportKind, KindDefinition } from "./fields";
import { classesDefinition } from "./academic/classes";
import { subjectsDefinition } from "./academic/subjects";
import { guardiansDefinition } from "./people/guardians";
import { feesDefinition } from "./finance/fees";
import { duesDefinition } from "./finance/dues";
import { enquiriesDefinition } from "./people/enquiries";
import { membersDefinition } from "./people/members";
import { booksDefinition } from "./campus/books";
import { transportDefinition } from "./campus/transport";

export type { ImportKind } from "./fields";

/**
 * The things an institution can bring in from a spreadsheet besides students and staff. Each says
 * where it is sent, what a row is called, which columns it can fill, and what to show in the
 * template: all in the institution's own words, so a college is asked for its programmes and a
 * training centre for its courses.
 */
export function kindDefinition(kind: ImportKind, terms: Terms): KindDefinition {
  switch (kind) {
    case "classes":
      return classesDefinition(terms);
    case "subjects":
      return subjectsDefinition(terms);
    case "guardians":
      return guardiansDefinition(terms);
    case "fees":
      return feesDefinition(terms);
    case "dues":
      return duesDefinition(terms);
    case "enquiries":
      return enquiriesDefinition(terms);
    case "members":
      return membersDefinition();
    case "books":
      return booksDefinition();
    case "transport":
      return transportDefinition(terms);
  }
}

/** The file to download and fill in: the headings, and two rows showing what to write. */
export function templateRows(definition: KindDefinition): SheetFile {
  const shown = definition.fields.filter(
    (item) => item.example !== "" || (item.second ?? "") !== "",
  );
  return {
    headers: shown.map((item) => item.label),
    rows: [shown.map((item) => item.example), shown.map((item) => item.second ?? item.example)],
  };
}
