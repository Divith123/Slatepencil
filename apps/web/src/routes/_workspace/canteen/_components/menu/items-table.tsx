import { useMemo } from "react";

import { IconCash, IconForkKnife, IconHeartHand, IconTag, Tag, Text } from "@repo/ui";

import { ALLERGEN_LABELS, DIET_LABELS, SLOT_LABELS, type ItemDto } from "@/lib/domain/canteen";
import { weekdaysLabel } from "@/lib/domain/calendar";

import { DataGrid } from "@/routes/_components/data-grid/data-grid";
import type { GridColumn } from "@/routes/_components/data-grid/grid-types";
import { useMoney } from "@/lib/format/currency-context";

/** The dishes as a table: what each is, what it holds, and whether it can be sold today. */
export function ItemsTable({
  items,
  total,
  pending,
  openId,
  onOpen,
}: {
  items: ItemDto[];
  total: number;
  pending: boolean;
  openId: string | null;
  onOpen?: (id: string) => void;
}) {
  const money = useMoney();
  const columns = useMemo<GridColumn<ItemDto>[]>(
    () => [
      {
        id: "name",
        label: "Dish",
        icon: <IconForkKnife />,
        width: 220,
        primary: true,
        render: (item) => (
          <Text weight="medium" color={item.retired ? "tertiary" : "primary"}>
            {item.name}
          </Text>
        ),
      },
      {
        id: "slot",
        label: "Meal",
        icon: <IconTag />,
        width: 110,
        render: (item) => <Text>{SLOT_LABELS[item.slot]}</Text>,
      },
      {
        id: "price",
        label: "Price",
        icon: <IconCash />,
        width: 100,
        render: (item) => <Text>{money(item.price)}</Text>,
      },
      {
        id: "holds",
        label: "Holds",
        icon: <IconHeartHand />,
        width: 280,
        render: (item) =>
          !item.checked ? (
            <Tag color="orange" weight="medium">
              Ingredients not checked
            </Tag>
          ) : (
            <span>
              {item.allergens.length === 0 ? (
                <Text color="tertiary">No allergens</Text>
              ) : (
                item.allergens.map((allergen) => (
                  <Tag key={allergen} color="amber">
                    {ALLERGEN_LABELS[allergen]}
                  </Tag>
                ))
              )}
              {item.diets.map((diet) => (
                <Tag key={diet} color="gray">
                  {DIET_LABELS[diet]}
                </Tag>
              ))}
            </span>
          ),
      },
      {
        id: "days",
        label: "Days",
        icon: <IconTag />,
        width: 120,
        tone: "secondary",
        render: (item) => <Text color="secondary">{weekdaysLabel(item.weekdays)}</Text>,
      },
      {
        id: "stock",
        label: "Left",
        icon: <IconTag />,
        width: 80,
        render: (item) => <Text>{item.stock === null ? "—" : String(item.stock)}</Text>,
      },
      {
        id: "state",
        label: "Now",
        icon: <IconTag />,
        width: 120,
        render: (item) =>
          item.retired ? (
            <Tag color="gray">Retired</Tag>
          ) : item.available ? (
            <Tag color="green" weight="medium">
              On sale
            </Tag>
          ) : (
            <Tag color="gray">Not on sale</Tag>
          ),
      },
    ],
    [money],
  );

  return (
    <DataGrid
      label="Dishes"
      storageKey="canteen-items"
      columns={columns}
      rows={items}
      rowName={(item) => item.name}
      openId={openId}
      onOpen={onOpen}
      pending={pending}
      total={total}
      noun={total === 1 ? "dish" : "dishes"}
    />
  );
}
