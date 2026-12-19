import { useMemo } from "react";

import { formatMoney } from "@/lib/domain/money";
import { describeValue, type SchemeDto } from "@/lib/domain/scholarships";
import {
  IconBank,
  IconCalendar,
  IconGift,
  IconHeartHand,
  IconPercent,
  IconTarget,
  IconUsersGroup,
  OverflowingTextWithTooltip,
  Tag,
} from "@repo/ui";

import type { GridColumn } from "@/routes/_components/data-grid/grid-types";
import { useFormatDate } from "@/lib/time/date-format-context";
import { useCurrency } from "@/lib/format/currency-context";
import { SCHEME_STATUS } from "../../_lib/format";

export function useSchemeColumns(): GridColumn<SchemeDto>[] {
  const currency = useCurrency();
  const formatDate = useFormatDate();
  return useMemo(
    () => [
      {
        id: "name",
        label: "Scholarship",
        icon: <IconGift />,
        width: 240,
        primary: true,
        render: (row) => <OverflowingTextWithTooltip text={row.name} />,
      },
      {
        id: "gives",
        label: "Gives",
        icon: <IconPercent />,
        width: 170,
        tone: "secondary",
        render: (row) => describeValue(row.kind, row.value, currency),
      },
      {
        id: "state",
        label: "State",
        icon: <IconTarget />,
        width: 190,
        render: (row) => (
          <Tag color={SCHEME_STATUS[row.status].color} weight="medium">
            {SCHEME_STATUS[row.status].label}
          </Tag>
        ),
      },
      {
        id: "covers",
        label: "Fees falling due",
        icon: <IconCalendar />,
        width: 230,
        tone: "secondary",
        render: (row) => `${formatDate(row.validFrom)} to ${formatDate(row.validTo)}`,
      },
      {
        id: "awards",
        label: "Awards",
        icon: <IconUsersGroup />,
        width: 170,
        tone: "secondary",
        render: (row) =>
          `${row.approved}${row.seats === null ? "" : ` of ${row.seats}`} in force${row.pending > 0 ? `, ${row.pending} waiting` : ""}`,
      },
      {
        id: "money",
        label: "Taken off fees",
        icon: <IconBank />,
        width: 220,
        tone: "secondary",
        render: (row) =>
          row.budget === null
            ? formatMoney(row.awarded, currency)
            : `${formatMoney(row.awarded, currency)} of ${formatMoney(row.budget, currency)}`,
      },
      {
        id: "funder",
        label: "Paid for by",
        icon: <IconHeartHand />,
        width: 200,
        tone: "secondary",
        render: (row) => <OverflowingTextWithTooltip text={row.funder} />,
      },
    ],
    [currency, formatDate],
  );
}
