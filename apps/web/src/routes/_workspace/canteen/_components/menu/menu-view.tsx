import { useCallback, useState } from "react";

import { SegmentedControl, Switch, Text } from "@repo/ui";

import type { ItemDto, PlanDto } from "@/lib/domain/canteen";

import { EmptyList } from "@/routes/_components/lists/states/empty-list";
import {
  NewRecordButton,
  RecordListLayout,
  ViewName,
} from "@/routes/_components/records/layout/record-list-layout";
import { fetchItems, fetchPlans } from "../../_lib/canteen-api";
import { ItemPanel } from "./item-panel";
import { ItemsTable } from "./items-table";
import { PlanOfferPanel } from "./plan-offer-panel";
import { PlansOfferTable } from "./plans-offer-table";

type Part = "dishes" | "plans";
type Panel = { kind: "item"; id: string | null } | { kind: "plan"; id: string | null } | null;

/**
 * The menu: the dishes, and the meal plans that pay for some of them. Both are short lists, so
 * each is read whole. Anything taken off stays on the record, because orders and the ledger name it.
 */
export function MenuView({
  initialItems,
  initialPlans,
  canEdit,
}: {
  initialItems: ItemDto[];
  initialPlans: PlanDto[];
  /** Without it the menu can be read, which is all a cashier needs. */
  canEdit: boolean;
}) {
  const [part, setPart] = useState<Part>("dishes");
  const [items, setItems] = useState(initialItems);
  const [plans, setPlans] = useState(initialPlans);
  const [withRetired, setWithRetired] = useState(false);
  const [panel, setPanel] = useState<Panel>(null);

  const reload = useCallback(async (retired: boolean) => {
    const [nextItems, nextPlans] = await Promise.all([fetchItems(retired), fetchPlans(retired)]);
    setItems(nextItems);
    setPlans(nextPlans);
  }, []);

  const dishes = part === "dishes";
  const open = panel?.id ?? null;
  const openItem = panel?.kind === "item" ? items.find((one) => one.id === open) : undefined;
  const openPlan = panel?.kind === "plan" ? plans.find((one) => one.id === open) : undefined;
  const count = dishes ? items.length : plans.length;

  function done() {
    setPanel(null);
    void reload(withRetired);
  }

  return (
    <RecordListLayout
      actions={
        canEdit ? (
          <NewRecordButton
            label={dishes ? "Add a dish" : "Offer a meal plan"}
            onClick={() => setPanel({ kind: dishes ? "item" : "plan", id: null })}
          />
        ) : undefined
      }
      empty={
        count === 0 && !withRetired ? (
          <EmptyList
            title={dishes ? "No dishes yet" : "No meal plans yet"}
            description={
              dishes
                ? "Add what the canteen sells. Say what each dish holds, so the counter can keep it from anyone it would harm."
                : "A meal plan pays for one meal a day over a period. Offer one, then sign people up under Meal plans."
            }
            actions={[
              canEdit && {
                label: dishes ? "Add a dish" : "Offer a meal plan",
                onClick: () => setPanel({ kind: dishes ? "item" : "plan", id: null }),
              },
            ]}
          />
        ) : undefined
      }
      viewBar={{
        "aria-label": "Menu view",
        start: <ViewName name={dishes ? "Dishes" : "Meal plans on offer"} count={count} />,
        details: (
          <SegmentedControl
            aria-label="Dishes or meal plans"
            value={part}
            onValueChange={(next) => {
              setPart(next === "plans" ? "plans" : "dishes");
              setPanel(null);
            }}
            options={[
              { value: "dishes", label: "Dishes" },
              { value: "plans", label: "Meal plans" },
            ]}
          />
        ),
        end: (
          <div className={"slatepencil-d_flex slatepencil-ai_center slatepencil-gap_2"}>
            <Text color="secondary">Show retired</Text>
            <Switch
              aria-label="Show retired"
              checked={withRetired}
              onCheckedChange={(next) => {
                setWithRetired(next);
                void reload(next);
              }}
            />
          </div>
        ),
      }}
      panel={{
        open: panel !== null,
        label: dishes ? "Dish" : "Meal plan",
        content:
          panel?.kind === "item" && (panel.id === null || openItem) ? (
            <ItemPanel
              key={panel.id ?? "new"}
              item={openItem ?? null}
              onDone={done}
              onClose={() => setPanel(null)}
            />
          ) : panel?.kind === "plan" && (panel.id === null || openPlan) ? (
            <PlanOfferPanel
              key={panel.id ?? "new"}
              plan={openPlan ?? null}
              onDone={done}
              onClose={() => setPanel(null)}
            />
          ) : null,
      }}
    >
      {dishes ? (
        <ItemsTable
          items={items}
          total={items.length}
          pending={false}
          openId={panel?.kind === "item" ? panel.id : null}
          onOpen={canEdit ? (id) => setPanel({ kind: "item", id }) : undefined}
        />
      ) : (
        <PlansOfferTable
          plans={plans}
          total={plans.length}
          pending={false}
          openId={panel?.kind === "plan" ? panel.id : null}
          onOpen={canEdit ? (id) => setPanel({ kind: "plan", id }) : undefined}
        />
      )}
    </RecordListLayout>
  );
}
