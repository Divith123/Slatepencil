import { useMemo } from "react";

import { IconAlignLeft, IconClock, IconHeartHand, IconUser, Text } from "@repo/ui";

import { DataGrid } from "@/routes/_components/data-grid/data-grid";
import type { GridColumn } from "@/routes/_components/data-grid/grid-types";
import { useTerms } from "@/lib/institution/terms-context";
import { stampOf } from "@/lib/time/stamps";
import type { DietRow } from "../../_lib/rows";
import { DietTags } from "./diet-tags";

/** The diet records as a table: whose, what they must not eat, and the diets they follow. */
export function DietsTable({
  diets,
  total,
  pending,
  openId,
  onOpen,
  onEndReached,
}: {
  diets: DietRow[];
  total: number;
  pending: boolean;
  openId: string | null;
  onOpen: (id: string) => void;
  onEndReached: () => void;
}) {
  const terms = useTerms();
  const columns = useMemo<GridColumn<DietRow>[]>(
    () => [
      {
        id: "who",
        label: terms.person.one,
        icon: <IconUser />,
        width: 220,
        primary: true,
        render: (diet) => <Text weight="medium">{diet.name}</Text>,
      },
      {
        id: "group",
        label: terms.group.one,
        icon: <IconUser />,
        width: 120,
        tone: "secondary",
        render: (diet) => <Text color="secondary">{diet.className || "—"}</Text>,
      },
      {
        id: "holds",
        label: "Must avoid, and follows",
        icon: <IconHeartHand />,
        width: 380,
        render: (diet) =>
          diet.allergens.length === 0 && diet.diets.length === 0 ? (
            <Text color="tertiary">Nothing on record</Text>
          ) : (
            <span>
              <DietTags allergens={diet.allergens} diets={diet.diets} />
            </span>
          ),
      },
      {
        id: "note",
        label: "Note",
        icon: <IconAlignLeft />,
        width: 240,
        tone: "secondary",
        render: (diet) => <Text color="secondary">{diet.note || "—"}</Text>,
      },
      {
        id: "updated",
        label: "Changed",
        icon: <IconClock />,
        width: 170,
        tone: "secondary",
        render: (diet) => (
          <Text color="secondary">{diet.updatedAt ? stampOf(diet.updatedAt) : "—"}</Text>
        ),
      },
    ],
    [terms],
  );

  return (
    <DataGrid
      label="Diet records"
      storageKey="canteen-diets"
      columns={columns}
      rows={diets}
      rowName={(diet) => diet.name}
      openId={openId}
      onOpen={onOpen}
      onEndReached={onEndReached}
      pending={pending}
      total={total}
      noun={total === 1 ? "record" : "records"}
    />
  );
}
