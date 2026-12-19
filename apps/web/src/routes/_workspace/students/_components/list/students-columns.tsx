import { useMemo } from "react";

import {
  IconCalendar,
  IconPhone,
  IconSchool,
  IconUser,
  IconUsers,
  Icon123,
  IconLayers,
  OverflowingTextWithTooltip,
} from "@repo/ui";

import type { GridColumn } from "@/routes/_components/data-grid/grid-types";
import { personNameColumn } from "@/routes/_components/data-grid/columns/name-column";
import { lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";
import { useFormatDate } from "@/lib/time/date-format-context";
import { updateStudent, type StudentInput } from "../../_lib/students-api";
import { summaryOf } from "../../_lib/types";
import type { SchoolClass } from "@/lib/directory/classes";
import { GENDER_LABELS, type Gender, type StudentSummary } from "@/lib/directory/students";

const GENDER_OPTIONS = (Object.keys(GENDER_LABELS) as Gender[]).map((value) => ({
  value,
  label: GENDER_LABELS[value],
}));

/**
 * The columns of the students table: what each shows, how it sorts, and how it is changed in
 * place. Changing one saves it and hands the updated row back to the list.
 */
export function useStudentColumns(
  classes: readonly SchoolClass[],
  canEdit: boolean,
  onChanged: (student: StudentSummary) => void,
): GridColumn<StudentSummary>[] {
  const formatDate = useFormatDate();
  const terms = useTerms();

  return useMemo(() => {
    async function change(row: StudentSummary, input: StudentInput) {
      onChanged(summaryOf(await updateStudent(row.id, input)));
    }
    const editable = <T,>(editor: T): T | undefined => (canEdit ? editor : undefined);

    return [
      personNameColumn(canEdit, change),
      {
        id: "admission",
        label: terms.idNumber,
        icon: <Icon123 />,
        width: 130,
        tone: "secondary",
        sortKey: "admission",
        render: (row) => row.admissionNumber ?? "",
        editor: editable({
          kind: "text",
          label: terms.idNumber,
          value: (row) => row.admissionNumber ?? "",
          clearable: true,
          save: (row, next) => change(row, { admissionNumber: next }),
        }),
      },
      {
        id: "class",
        label: terms.group.one,
        icon: <IconSchool />,
        width: 140,
        sortKey: "class",
        render: (row) => row.className ?? "",
        editor: editable({
          kind: "select",
          label: terms.group.one,
          value: (row) => row.classId,
          options: () => classes.map((item) => ({ value: item.id, label: item.name })),
          clearLabel: `No ${lower(terms.group.one)}`,
          save: (row, next) => change(row, { classId: next, sectionId: null }),
        }),
      },
      {
        id: "section",
        label: terms.section.one,
        icon: <IconLayers />,
        width: 110,
        sortKey: "section",
        render: (row) => row.sectionName ?? "",
        editor: editable({
          kind: "select",
          label: terms.section.one,
          value: (row) => row.sectionId,
          options: (row) =>
            (classes.find((item) => item.id === row.classId)?.sections ?? []).map((section) => ({
              value: section.id,
              label: section.name,
            })),
          clearLabel: `No ${lower(terms.section.one)}`,
          save: (row, next) => change(row, { sectionId: next }),
        }),
      },
      {
        id: "gender",
        label: "Gender",
        icon: <IconUser />,
        width: 110,
        tone: "secondary",
        sortKey: "gender",
        render: (row) => (row.gender ? GENDER_LABELS[row.gender] : ""),
        editor: editable({
          kind: "select",
          label: "Gender",
          value: (row) => row.gender,
          options: () => GENDER_OPTIONS,
          clearLabel: "Not set",
          save: (row, next) => change(row, { gender: next }),
        }),
      },
      {
        id: "dob",
        label: "Date of birth",
        icon: <IconCalendar />,
        width: 130,
        tone: "secondary",
        sortKey: "dob",
        render: (row) => formatDate(row.dateOfBirth),
        editor: editable({
          kind: "date",
          label: "Date of birth",
          value: (row) => row.dateOfBirth,
          clearable: true,
          save: (row, next) => change(row, { dateOfBirth: next }),
        }),
      },
      {
        id: "guardian",
        label: terms.guardian.one,
        icon: <IconUsers />,
        width: 180,
        sortKey: "guardian",
        render: (row) => <OverflowingTextWithTooltip text={row.guardianName ?? ""} />,
      },
      {
        id: "phone",
        label: "Phone",
        icon: <IconPhone />,
        width: 150,
        tone: "secondary",
        sortKey: "phone",
        render: (row) => row.guardianPhone ?? "",
      },
    ];
  }, [classes, canEdit, onChanged, terms, formatDate]);
}
