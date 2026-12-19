import { IconAlignLeft } from "@repo/ui";

import { PersonName } from "@/routes/_components/records/record-table-parts";
import { fullName, splitName } from "@/routes/_components/data-grid/columns/person-name";
import type { GridColumn } from "../grid-types";

interface Named {
  id: string;
  firstName: string;
  lastName: string;
}

/**
 * The first column of a table of people: their coloured initial and name, kept in view when the
 * table scrolls sideways. Changing the name splits what was typed into first and last name.
 */
export function personNameColumn<Row extends Named>(
  canEdit: boolean,
  save: (row: Row, names: { firstName: string; lastName: string }) => Promise<void>,
): GridColumn<Row> {
  return {
    id: "name",
    label: "Name",
    icon: <IconAlignLeft />,
    width: 250,
    primary: true,
    sortKey: "name",
    render: (row) => <PersonName id={row.id} name={fullName(row)} />,
    editor: canEdit
      ? {
          kind: "text",
          label: "Name",
          value: fullName,
          save: (row, next) => save(row, splitName(next, row)),
        }
      : undefined,
  };
}
