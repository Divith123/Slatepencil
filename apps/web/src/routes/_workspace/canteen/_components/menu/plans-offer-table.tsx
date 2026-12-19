import { useMemo } from "react";

import { IconCash, IconTag, IconTicket, Tag, Text } from "@repo/ui";

import { SLOT_LABELS, type PlanDto } from "@/lib/domain/canteen";
import { weekdaysLabel } from "@/lib/domain/calendar";

import { DataGrid } from "@/routes/_components/data-grid/data-grid";
import type { GridColumn } from "@/routes/_components/data-grid/grid-types";
import { useMoney } from "@/lib/format/currency-context";

/** The meal plans on offer as a table. */
export function PlansOfferTable({
  plans,
  total,
  pending,
  openId,
  onOpen,
}: {
  plans: PlanDto[];
  total: number;
  pending: boolean;
  openId: string | null;
  onOpen?: (id: string) => void;
}) {
  const money = useMoney();
  const columns = useMemo<GridColumn<PlanDto>[]>(
    () => [
      {
        id: "name",
        label: "Plan",
        icon: <IconTicket />,
        width: 240,
        primary: true,
        render: (plan) => (
          <Text weight="medium" color={plan.retired ? "tertiary" : "primary"}>
            {plan.name}
          </Text>
        ),
      },
      {
        id: "slot",
        label: "Pays for",
        icon: <IconTag />,
        width: 120,
        render: (plan) => <Text>{SLOT_LABELS[plan.slot]}</Text>,
      },
      {
        id: "days",
        label: "Days",
        icon: <IconTag />,
        width: 140,
        tone: "secondary",
        render: (plan) => <Text color="secondary">{weekdaysLabel(plan.weekdays)}</Text>,
      },
      {
        id: "price",
        label: "Price",
        icon: <IconCash />,
        width: 110,
        render: (plan) => <Text>{money(plan.price)}</Text>,
      },
      {
        id: "state",
        label: "Now",
        icon: <IconTag />,
        width: 110,
        render: (plan) =>
          plan.retired ? (
            <Tag color="gray">Withdrawn</Tag>
          ) : (
            <Tag color="green" weight="medium">
              Offered
            </Tag>
          ),
      },
    ],
    [money],
  );

  return (
    <DataGrid
      label="Meal plans on offer"
      storageKey="canteen-plan-offers"
      columns={columns}
      rows={plans}
      rowName={(plan) => plan.name}
      openId={openId}
      onOpen={onOpen}
      pending={pending}
      total={total}
      noun={total === 1 ? "plan" : "plans"}
    />
  );
}
