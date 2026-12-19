import { useMemo } from "react";

import { IconCalendar, IconCash, IconTag, IconTicket, IconUser, Tag, Text } from "@repo/ui";

import { SLOT_LABELS, type EnrolmentDto, type EnrolmentState } from "@/lib/domain/canteen";
import { weekdaysLabel } from "@/lib/domain/calendar";

import { DataGrid } from "@/routes/_components/data-grid/data-grid";
import type { GridColumn } from "@/routes/_components/data-grid/grid-types";
import { useTerms } from "@/lib/institution/terms-context";
import { useMoney } from "@/lib/format/currency-context";
import { useFormatDate } from "@/lib/time/date-format-context";

const STATE: Record<EnrolmentState, { label: string; color: "green" | "sky" | "gray" | "amber" }> =
  {
    upcoming: { label: "Starts later", color: "sky" },
    running: { label: "Running", color: "green" },
    ended: { label: "Ended", color: "gray" },
    cancelled: { label: "Cancelled", color: "amber" },
  };

export function EnrolmentStateTag({ state }: { state: EnrolmentState }) {
  return (
    <Tag color={STATE[state].color} weight="medium">
      {STATE[state].label}
    </Tag>
  );
}

/** The meal plans people have taken: whose, which, for how long, and where each stands. */
export function EnrolmentsTable({
  enrolments,
  total,
  pending,
  openId,
  onOpen,
  onEndReached,
}: {
  enrolments: EnrolmentDto[];
  total: number;
  pending: boolean;
  openId: string | null;
  onOpen: (id: string) => void;
  onEndReached: () => void;
}) {
  const terms = useTerms();
  const money = useMoney();
  const formatDate = useFormatDate();
  const columns = useMemo<GridColumn<EnrolmentDto>[]>(
    () => [
      {
        id: "who",
        label: terms.person.one,
        icon: <IconUser />,
        width: 200,
        primary: true,
        render: (one) => <Text weight="medium">{one.studentName}</Text>,
      },
      {
        id: "plan",
        label: "Plan",
        icon: <IconTicket />,
        width: 200,
        render: (one) => <Text>{one.planName}</Text>,
      },
      {
        id: "slot",
        label: "Pays for",
        icon: <IconTag />,
        width: 110,
        render: (one) => <Text>{SLOT_LABELS[one.slot]}</Text>,
      },
      {
        id: "days",
        label: "Days",
        icon: <IconCalendar />,
        width: 130,
        tone: "secondary",
        render: (one) => <Text color="secondary">{weekdaysLabel(one.weekdays)}</Text>,
      },
      {
        id: "period",
        label: "From to",
        icon: <IconCalendar />,
        width: 220,
        render: (one) => <Text>{`${formatDate(one.fromDay)} to ${formatDate(one.toDay)}`}</Text>,
      },
      {
        id: "price",
        label: "Paid",
        icon: <IconCash />,
        width: 100,
        render: (one) => <Text>{money(one.price)}</Text>,
      },
      {
        id: "state",
        label: "Now",
        icon: <IconTag />,
        width: 130,
        render: (one) => <EnrolmentStateTag state={one.state} />,
      },
    ],
    [terms, money, formatDate],
  );

  return (
    <DataGrid
      label="Meal plans"
      storageKey="canteen-enrolments"
      columns={columns}
      rows={enrolments}
      rowName={(one) => `${one.studentName}, ${one.planName}`}
      openId={openId}
      onOpen={onOpen}
      onEndReached={onEndReached}
      pending={pending}
      total={total}
      noun={total === 1 ? "meal plan" : "meal plans"}
    />
  );
}
