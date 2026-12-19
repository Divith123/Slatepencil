import type { ExportDatasetId, ImportKind, RestoreCheckEntry } from "@/lib/domain/data-records";
import {
  IconBankCard,
  IconBook,
  IconBriefcase,
  IconCash,
  IconMortarboard,
  IconReceipt,
  IconSchool,
  IconUsers,
  type IconComponent,
  type ThemeColor,
} from "@repo/ui";

import { lower, type Terms } from "@/lib/institution/terms";

export interface ListGroup {
  title: string;
  datasets: ExportDatasetId[];
}

/** The lists as the page groups them, in the order they are shown. */
export const LIST_GROUPS: readonly ListGroup[] = [
  { title: "People", datasets: ["students", "guardians", "staff"] },
  { title: "Academics", datasets: ["classes"] },
  { title: "Fees", datasets: ["fee-structure", "fee-dues", "accounting-journal"] },
  { title: "Library", datasets: ["books"] },
];

/** The icon and colour each list is known by, here and in the history. */
export const LIST_LOOKS: Record<ExportDatasetId, { icon: IconComponent; color: ThemeColor }> = {
  students: { icon: IconMortarboard, color: "pink" },
  guardians: { icon: IconUsers, color: "violet" },
  staff: { icon: IconBriefcase, color: "orange" },
  classes: { icon: IconSchool, color: "green" },
  "fee-structure": { icon: IconBankCard, color: "amber" },
  "fee-dues": { icon: IconReceipt, color: "red" },
  "accounting-journal": { icon: IconCash, color: "sky" },
  books: { icon: IconBook, color: "turquoise" },
};

export interface ListInfo {
  name: string;
  /** What is in the file, in a line. */
  summary: string;
}

/**
 * What each list is called and holds, in the institution's own words: a school's students are a
 * training centre's learners. The staff list is always "Staff", since it holds everyone employed.
 */
export function describeLists(terms: Terms): Record<ExportDatasetId, ListInfo> {
  const group = lower(terms.group.one);
  return {
    students: {
      name: terms.person.many,
      summary: `Names, ${lower(terms.idNumber)}, ${lower(terms.group.many)}, status, date of birth and address`,
    },
    guardians: {
      name: terms.guardian.many,
      summary: `Each ${lower(terms.guardian.one)} with the ${lower(terms.person.one)} they belong to, relation, phone and email`,
    },
    staff: {
      name: "Staff",
      summary: "Employee ID, role, department, contact details and joining date",
    },
    classes: {
      name: `${terms.group.many} and ${lower(terms.section.many)}`,
      summary: `Each ${group} with its stage, ${lower(terms.section.many)} and capacity`,
    },
    "fee-structure": {
      name: "Fee structure",
      summary: `Each fee with its amount, ${group} and due date`,
    },
    "fee-dues": {
      name: "Fee dues",
      summary: "Every charge with its discount, the amount paid and the balance",
    },
    "accounting-journal": {
      name: "Accounting journal",
      summary: "Every bill, receipt and refund as balanced double-entry lines",
    },
    books: {
      name: "Books",
      summary: "Title, author, ISBN, category and copies on the shelf",
    },
  };
}

/** What each kind of import brings in, as the import log names it. */
export function describeImports(terms: Terms): Record<ImportKind, string> {
  return {
    students: terms.person.many,
    guardians: terms.guardian.many,
    staff: "Staff",
    classes: `${terms.group.many} and ${lower(terms.section.many)}`,
    subjects: terms.subject.many,
    fees: "Fee structure",
    dues: "Opening dues",
    enquiries: "Enquiries",
    books: "Books",
    transport: "Transport seats",
  };
}

const rows = (count: number) => `${count.toLocaleString("en-US")} ${count === 1 ? "row" : "rows"}`;

/** What a restore check found, in a line: that the list would come back whole, or what would not. */
export function restoreVerdict(check: RestoreCheckEntry): string {
  if (check.passed) return `Every one of the ${rows(check.rowCount)} would come back as it is.`;
  const parts = [
    check.wouldAdd > 0 ? `${rows(check.wouldAdd)} would be added a second time` : null,
    check.wouldRefuse > 0 ? `${rows(check.wouldRefuse)} would be left out` : null,
  ].filter((part): part is string => part !== null);
  return `Brought back from a download, ${parts.join(" and ")}.`;
}
