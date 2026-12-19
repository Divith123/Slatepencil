import { useMemo } from "react";

import type { FormDto } from "@/lib/domain/forms";
import {
  IconCalendar,
  IconCheckbox,
  IconClock,
  IconTarget,
  IconUser,
  IconUsersGroup,
  OverflowingTextWithTooltip,
  Tag,
} from "@repo/ui";

import type { GridColumn } from "@/routes/_components/data-grid/grid-types";
import { useFormatDate } from "@/lib/time/date-format-context";
import { relativeTime } from "@/lib/time/dates";
import { FORM_STATUS, kindLabel } from "../../_lib/format";

export function useFormColumns(): GridColumn<FormDto>[] {
  const formatDate = useFormatDate();
  return useMemo(
    () => [
      {
        id: "name",
        label: "Form",
        icon: <IconCheckbox />,
        width: 280,
        primary: true,
        render: (row) => <OverflowingTextWithTooltip text={row.name} />,
      },
      {
        id: "kind",
        label: "Kind",
        icon: <IconTarget />,
        width: 120,
        tone: "secondary",
        render: (row) => kindLabel(row.kind),
      },
      {
        id: "state",
        label: "State",
        icon: <IconClock />,
        width: 190,
        render: (row) => (
          <Tag color={FORM_STATUS[row.status].color} weight="medium">
            {FORM_STATUS[row.status].label}
          </Tag>
        ),
      },
      {
        id: "answers",
        label: "Answered",
        icon: <IconUsersGroup />,
        width: 150,
        tone: "secondary",
        render: (row) =>
          row.version === 0 ? "Not sent yet" : `${row.answered} of ${row.recipients}`,
      },
      {
        id: "closes",
        label: "Takes answers until",
        icon: <IconCalendar />,
        width: 190,
        tone: "secondary",
        render: (row) => (row.closesOn ? formatDate(row.closesOn) : "No end"),
      },
      {
        id: "author",
        label: "Written by",
        icon: <IconUser />,
        width: 190,
        tone: "secondary",
        render: (row) => <OverflowingTextWithTooltip text={row.createdByName} />,
      },
      {
        id: "changed",
        label: "Changed",
        icon: <IconClock />,
        width: 120,
        tone: "secondary",
        render: (row) => relativeTime(row.updatedAt),
      },
    ],
    [formatDate],
  );
}
