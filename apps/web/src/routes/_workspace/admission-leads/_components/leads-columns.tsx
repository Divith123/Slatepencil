import { useMemo } from "react";

import {
  IconCalendar,
  IconClock,
  IconComment,
  IconFlag,
  IconSchool,
  IconTask,
  IconUserStar,
  OverflowingTextWithTooltip,
} from "@repo/ui";

import type { GridColumn } from "@/routes/_components/data-grid/grid-types";
import { personNameColumn } from "@/routes/_components/data-grid/columns/name-column";
import { useTerms } from "@/lib/institution/terms-context";
import { useDateFormat, useFormatDate } from "@/lib/time/date-format-context";
import { updateApplicant, type ApplicantInput } from "../../admissions/_lib/admissions-api";
import { StageTag } from "../../admissions/_components/stage-tag";
import { guardianPhoneColumns, sourceColumn } from "../../admissions/_components/contact-columns";
import { contactText, followUpText } from "../_lib/lead-format";
import type { Lead } from "../_lib/types";
import type { Member } from "@/lib/directory/members";

/**
 * The columns of the leads inbox. Name, contact and source change in place as they do on the
 * admissions table; the owner changes in place too, because handing a lead over is everyday work.
 * The stage does not: moving it has rules, and is done on the record.
 */
export function useLeadColumns(
  canEdit: boolean,
  members: readonly Member[],
  onChanged: (lead: Lead) => void,
): GridColumn<Lead>[] {
  const formatDate = useFormatDate();
  const dateFormat = useDateFormat();
  const terms = useTerms();

  return useMemo(() => {
    async function change(row: Lead, input: ApplicantInput) {
      const changed = await updateApplicant(row.id, input);
      onChanged({ ...changed, nextAction: row.nextAction });
    }
    const editable = <T,>(editor: T): T | undefined => (canEdit ? editor : undefined);
    const text = (
      label: string,
      read: (row: Lead) => string,
      key: keyof ApplicantInput,
      type?: "tel" | "email",
    ) =>
      editable({
        kind: "text" as const,
        label,
        type,
        value: read,
        clearable: true,
        save: (row: Lead, next: string) => change(row, { [key]: next }),
      });

    return [
      personNameColumn<Lead>(canEdit, change),
      {
        id: "stage",
        label: "Stage",
        icon: <IconTask />,
        width: 120,
        sortKey: "stage",
        render: (row) => <StageTag stage={row.stage} />,
      },
      {
        id: "owner",
        label: "Owner",
        icon: <IconUserStar />,
        width: 150,
        tone: (row) => (row.ownerName === "" ? "tertiary" : "primary"),
        render: (row) =>
          row.ownerName === "" ? "Nobody" : <OverflowingTextWithTooltip text={row.ownerName} />,
        editor: editable({
          kind: "select",
          label: "Who is chasing this lead",
          value: (row) => row.ownerId,
          options: () => members.map((member) => ({ value: member.id, label: member.name })),
          clearLabel: "Nobody",
          save: async (row, next) => change(row, { ownerId: next }),
        }),
      },
      {
        id: "followUp",
        label: "Follow-up",
        icon: <IconClock />,
        width: 220,
        tone: (row) => (row.nextAction?.overdue ? "primary" : "secondary"),
        render: (row) => (
          <OverflowingTextWithTooltip text={followUpText(row.nextAction, dateFormat)} />
        ),
      },
      {
        id: "contacted",
        label: "Contacted",
        icon: <IconComment />,
        width: 130,
        tone: (row) => (row.contactedOn === null ? "tertiary" : "secondary"),
        render: (row) => contactText(row.contactedOn, dateFormat),
      },
      ...guardianPhoneColumns(terms.guardian.one, text),
      sourceColumn(editable, change),
      {
        id: "campaign",
        label: "Campaign",
        icon: <IconFlag />,
        width: 160,
        tone: "secondary",
        render: (row) => <OverflowingTextWithTooltip text={row.campaign} />,
        editor: text("Campaign", (row) => row.campaign, "campaign"),
      },
      {
        id: "class",
        label: `${terms.group.one} applied for`,
        icon: <IconSchool />,
        width: 170,
        tone: "secondary",
        sortKey: "class",
        render: (row) => row.className ?? "",
      },
      {
        id: "enquired",
        label: "Enquired",
        icon: <IconCalendar />,
        width: 120,
        tone: "secondary",
        sortKey: "enquired",
        render: (row) => formatDate(row.enquiredOn),
      },
    ];
  }, [canEdit, members, onChanged, terms, formatDate, dateFormat]);
}
