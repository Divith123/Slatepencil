import { Icon123, IconAlignLeft, IconSchool, OverflowingTextWithTooltip } from "@repo/ui";

import { PersonName } from "@/routes/_components/records/record-table-parts";
import type { Terms } from "@/lib/institution/terms";
import type { GridColumn } from "../grid-types";
import { fullName } from "./person-name";

/** What every list of students has to say about each one, whatever else it adds. */
interface StudentLike {
  id: string;
  firstName: string;
  lastName: string;
  admissionNumber: string | null;
  className: string | null;
}

/**
 * The first three columns of a list of students: who, their number, where they sit. The words
 * follow the institution, so a college asks for the roll number and the programme.
 */
export function studentColumns<Row extends StudentLike>(
  terms: Terms,
  nameWidth = 240,
): GridColumn<Row>[] {
  return [
    {
      id: "name",
      label: "Name",
      icon: <IconAlignLeft />,
      width: nameWidth,
      primary: true,
      render: (row) => <PersonName id={row.id} name={fullName(row)} />,
    },
    {
      id: "admission",
      label: terms.idNumber,
      icon: <Icon123 />,
      width: 130,
      tone: "secondary",
      render: (row) => row.admissionNumber ?? "",
    },
    {
      id: "class",
      label: terms.group.one,
      icon: <IconSchool />,
      width: 100,
      render: (row) => row.className ?? "",
    },
  ];
}

/** The first column of a list of named things: the name, kept in view and cut with a tooltip when long. */
export function namedColumn<Row extends { name: string }>(width = 240): GridColumn<Row> {
  return {
    id: "name",
    label: "Name",
    icon: <IconAlignLeft />,
    width,
    primary: true,
    render: (item) => <OverflowingTextWithTooltip text={item.name} />,
  };
}
