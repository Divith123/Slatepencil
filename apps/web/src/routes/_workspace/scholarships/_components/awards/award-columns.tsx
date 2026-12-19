import { useMemo } from "react";

import type { AwardDto } from "@/lib/domain/scholarships";
import { formatMoney } from "@/lib/domain/money";
import {
  IconBank,
  IconCalendar,
  IconGift,
  IconPercent,
  IconUser,
  OverflowingTextWithTooltip,
  Tag,
  IconMortarboard,
} from "@repo/ui";

import type { GridColumn } from "@/routes/_components/data-grid/grid-types";
import { useTerms } from "@/lib/institution/terms-context";
import { relativeTime } from "@/lib/time/dates";
import { useCurrency } from "@/lib/format/currency-context";
import { AWARD_STATUS } from "../../_lib/format";

export function useAwardColumns(): GridColumn<AwardDto>[] {
  const terms = useTerms();
  const currency = useCurrency();
  return useMemo(
    () => [
      {
        id: "person",
        label: terms.person.one,
        icon: <IconMortarboard />,
        width: 240,
        primary: true,
        render: (row) => <OverflowingTextWithTooltip text={row.student.name} />,
      },
      {
        id: "scheme",
        label: "Scholarship",
        icon: <IconGift />,
        width: 220,
        tone: "secondary",
        render: (row) => <OverflowingTextWithTooltip text={row.schemeName} />,
      },
      {
        id: "status",
        label: "State",
        icon: <IconPercent />,
        width: 210,
        render: (row) => (
          <Tag color={AWARD_STATUS[row.status].color} weight="medium">
            {AWARD_STATUS[row.status].label}
          </Tag>
        ),
      },
      {
        id: "taken",
        label: "Taken off fees",
        icon: <IconBank />,
        width: 160,
        tone: "secondary",
        render: (row) => (row.awarded > 0 ? formatMoney(row.awarded, currency) : "Nothing yet"),
      },
      {
        id: "raised",
        label: "Applied by",
        icon: <IconUser />,
        width: 220,
        tone: "secondary",
        render: (row) => `${row.raisedByName}, ${relativeTime(row.raisedAt)}`,
      },
      {
        id: "changed",
        label: "Changed",
        icon: <IconCalendar />,
        width: 120,
        tone: "secondary",
        render: (row) => relativeTime(row.updatedAt),
      },
    ],
    [terms, currency],
  );
}
