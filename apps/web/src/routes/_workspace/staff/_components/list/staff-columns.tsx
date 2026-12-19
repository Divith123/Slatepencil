import { useMemo } from "react";

import {
  Icon123,
  IconBriefcase,
  IconCalendar,
  IconKey,
  IconLayers,
  IconMail,
  IconMortarboard,
  IconPhone,
  IconShield,
  OverflowingTextWithTooltip,
  Tag,
} from "@repo/ui";

import type { GridColumn } from "@/routes/_components/data-grid/grid-types";
import { personNameColumn } from "@/routes/_components/data-grid/columns/name-column";
import { useTerms } from "@/lib/institution/terms-context";
import { useFormatDate } from "@/lib/time/date-format-context";
import {
  CATEGORIES,
  STATUSES,
  STATUS_COLORS,
  STATUS_LABELS,
  categoryLabel,
} from "../../_lib/format";
import { updateStaff, type StaffInput } from "../../_lib/staff-api";
import { type StaffCategory, type StaffMember, type StaffStatus } from "../../_lib/types";
import { AccessTag } from "../access-tag";

/**
 * The columns of the staff table: what each shows, how it sorts, and how it is changed in place.
 * Changing one saves it and hands the updated row back to the list.
 */
export function useStaffColumns(
  canEdit: boolean,
  onChanged: (member: StaffMember) => void,
): GridColumn<StaffMember>[] {
  const formatDate = useFormatDate();
  const terms = useTerms();

  return useMemo(() => {
    async function change(row: StaffMember, input: StaffInput) {
      onChanged(await updateStaff(row.id, input));
    }
    const editable = <T,>(editor: T): T | undefined => (canEdit ? editor : undefined);
    const text = (label: string, read: (row: StaffMember) => string, key: keyof StaffInput) =>
      editable({
        kind: "text" as const,
        label,
        value: read,
        clearable: true,
        save: (row: StaffMember, next: string) => change(row, { [key]: next }),
      });

    return [
      personNameColumn(canEdit, change),
      {
        id: "category",
        label: "Type",
        icon: <IconMortarboard />,
        width: 140,
        sortKey: "category",
        render: (row) => categoryLabel(row.category, terms),
        editor: editable({
          kind: "select",
          label: "Type of work",
          value: (row) => row.category,
          options: () =>
            CATEGORIES.map((value: StaffCategory) => ({
              value,
              label: categoryLabel(value, terms),
            })),
          save: async (row, next) => {
            if (next !== null) await change(row, { category: next });
          },
        }),
      },
      {
        id: "designation",
        label: "Designation",
        icon: <IconBriefcase />,
        width: 190,
        sortKey: "designation",
        render: (row) => <OverflowingTextWithTooltip text={row.designation} />,
        editor: text("Designation", (row) => row.designation, "designation"),
      },
      {
        id: "department",
        label: "Department",
        icon: <IconLayers />,
        width: 150,
        sortKey: "department",
        render: (row) => <OverflowingTextWithTooltip text={row.department} />,
        editor: text("Department", (row) => row.department, "department"),
      },
      {
        id: "status",
        label: "Status",
        icon: <IconShield />,
        width: 120,
        sortKey: "status",
        render: (row) => (
          <Tag color={STATUS_COLORS[row.status]} weight="medium" overflow="keep">
            {STATUS_LABELS[row.status]}
          </Tag>
        ),
        editor: editable({
          kind: "select",
          label: "Status",
          value: (row) => row.status,
          options: () =>
            STATUSES.map((value: StaffStatus) => ({ value, label: STATUS_LABELS[value] })),
          save: async (row, next) => {
            if (next !== null) await change(row, { status: next });
          },
        }),
      },
      {
        id: "access",
        label: "Sign-in",
        icon: <IconKey />,
        width: 200,
        render: (row) => <AccessTag access={row.access} />,
      },
      {
        id: "employee",
        label: "Employee ID",
        icon: <Icon123 />,
        width: 130,
        tone: "secondary",
        sortKey: "employee",
        render: (row) => row.employeeId ?? "",
        editor: text("Employee ID", (row) => row.employeeId ?? "", "employeeId"),
      },
      {
        id: "joined",
        label: "Joined",
        icon: <IconCalendar />,
        width: 120,
        tone: "secondary",
        sortKey: "joined",
        render: (row) => formatDate(row.joinedOn),
        editor: editable({
          kind: "date",
          label: "Joining date",
          value: (row) => row.joinedOn,
          clearable: true,
          save: (row, next) => change(row, { joinedOn: next }),
        }),
      },
      {
        id: "phone",
        label: "Phone",
        icon: <IconPhone />,
        width: 150,
        tone: "secondary",
        sortKey: "phone",
        render: (row) => row.phone,
        editor: editable({
          kind: "text",
          label: "Phone",
          type: "tel",
          value: (row) => row.phone,
          clearable: true,
          save: (row, next) => change(row, { phone: next }),
        }),
      },
      {
        id: "email",
        label: "Email",
        icon: <IconMail />,
        width: 220,
        tone: "secondary",
        sortKey: "email",
        render: (row) => <OverflowingTextWithTooltip text={row.email} />,
        editor: editable({
          kind: "text",
          label: "Email",
          type: "email",
          value: (row) => row.email,
          clearable: true,
          save: (row, next) => change(row, { email: next }),
        }),
      },
    ];
  }, [canEdit, onChanged, terms, formatDate]);
}
