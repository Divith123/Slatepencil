import { useMemo } from "react";

import {
  IconCalendar,
  IconFile,
  IconTask,
  IconMail,
  IconSchool,
  OverflowingTextWithTooltip,
} from "@repo/ui";

import type { GridColumn } from "@/routes/_components/data-grid/grid-types";
import { personNameColumn } from "@/routes/_components/data-grid/columns/name-column";
import { useTerms } from "@/lib/institution/terms-context";
import { useFormatDate } from "@/lib/time/date-format-context";
import { updateApplicant, type ApplicantInput } from "../../_lib/admissions-api";
import type { Applicant } from "../../_lib/types";
import { StageTag } from "../stage-tag";
import { guardianPhoneColumns, sourceColumn } from "../contact-columns";

/**
 * The columns of the admissions table. A person's name, contact and source can be changed in place;
 * the stage cannot, because moving it has rules and asks questions, and that is done on the record.
 */
export function useApplicantColumns(
  canEdit: boolean,
  onChanged: (applicant: Applicant) => void,
): GridColumn<Applicant>[] {
  const formatDate = useFormatDate();
  const terms = useTerms();

  return useMemo(() => {
    async function change(row: Applicant, input: ApplicantInput) {
      onChanged(await updateApplicant(row.id, input));
    }
    // A place that is held, or a student who was made, is no longer edited here.
    const editable = <T,>(editor: T): T | undefined => (canEdit ? editor : undefined);
    const text = (
      label: string,
      read: (row: Applicant) => string,
      key: keyof ApplicantInput,
      type?: "tel" | "email",
    ) =>
      editable({
        kind: "text" as const,
        label,
        type,
        value: read,
        clearable: true,
        save: (row: Applicant, next: string) => change(row, { [key]: next }),
      });

    return [
      personNameColumn(canEdit, change),
      {
        id: "stage",
        label: "Stage",
        icon: <IconTask />,
        width: 130,
        sortKey: "stage",
        render: (row) => <StageTag stage={row.stage} />,
      },
      {
        id: "class",
        label: `${terms.group.one} applied for`,
        icon: <IconSchool />,
        width: 170,
        sortKey: "class",
        render: (row) => row.className ?? "",
      },
      ...guardianPhoneColumns(terms.guardian.one, text),
      {
        id: "email",
        label: "Email",
        icon: <IconMail />,
        width: 220,
        tone: "secondary",
        render: (row) => <OverflowingTextWithTooltip text={row.email} />,
        editor: text("Email", (row) => row.email, "email", "email"),
      },
      sourceColumn(editable, change),
      {
        id: "enquired",
        label: "Enquired",
        icon: <IconCalendar />,
        width: 120,
        tone: "secondary",
        sortKey: "enquired",
        render: (row) => formatDate(row.enquiredOn),
      },
      {
        id: "papers",
        label: "Papers",
        icon: <IconFile />,
        width: 110,
        tone: "secondary",
        render: (row) =>
          row.papers.total === 0 ? "" : `${row.papers.verified} of ${row.papers.total}`,
      },
    ];
  }, [canEdit, onChanged, terms, formatDate]);
}
