import { useState } from "react";

import { Button, Field, Input, Text } from "@repo/ui";

import { CANTEEN_LIMITS, SLOTS, SLOT_LABELS, type PlanDto, type Slot } from "@/lib/domain/canteen";
import { parseMoney, toInputValue } from "@/lib/domain/money";

import { FormPanel } from "@/routes/_components/forms/frames/form-panel";
import { OptionSelect } from "@/routes/_components/forms/fields/option-select";
import { useCurrency } from "@/lib/format/currency-context";
import { useSaveAction } from "@/lib/ui/save-action";
import { addPlan, savePlan, setPlanRetired, type PlanPayload } from "../../_lib/canteen-api";
import { WeekdayPicker } from "./weekday-picker";
import { MoneyInput } from "@/routes/_components/forms/fields/money-input";

/**
 * A meal plan on offer: what it is called, which meal it pays for, on which days, and its price.
 * Changing it changes what the next person pays; whoever already bought it keeps what they bought.
 */
export function PlanOfferPanel({
  plan,
  onDone,
  onClose,
}: {
  plan: PlanDto | null;
  onDone: () => void;
  onClose: () => void;
}) {
  const currency = useCurrency();
  const [name, setName] = useState(plan?.name ?? "");
  const [slot, setSlot] = useState<Slot>(plan?.slot ?? "lunch");
  const [price, setPrice] = useState(plan ? toInputValue(plan.price, currency) : "");
  const [weekdays, setWeekdays] = useState<number | null>(plan?.weekdays ?? null);
  const { busy, error, run } = useSaveAction();

  const minor = parseMoney(price, currency);
  const ready = name.trim() !== "" && minor !== null && minor > 0;

  function save() {
    if (minor === null) return;
    const payload: PlanPayload = {
      name: name.trim(),
      slot,
      price: minor,
      weekdays: weekdays ?? undefined,
    };
    void run(
      () => (plan ? savePlan(plan.id, payload) : addPlan(payload)),
      "That plan could not be saved.",
      onDone,
    );
  }

  return (
    <FormPanel
      title={plan ? "Meal plan" : "Offer a meal plan"}
      submitLabel={plan ? "Save" : "Offer plan"}
      busy={busy}
      submitDisabled={!ready}
      error={error}
      secondary={
        plan ? (
          <Button
            type="button"
            disabled={busy}
            onClick={() =>
              void run(
                () => setPlanRetired(plan.id, !plan.retired),
                "That could not be done.",
                onDone,
              )
            }
          >
            {plan.retired ? "Offer again" : "Stop offering"}
          </Button>
        ) : undefined
      }
      onSubmit={save}
      onClose={onClose}
    >
      <div
        className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_3 slatepencil-p_3"}
      >
        <Field.Root>
          <Field.Label htmlFor="plan-name">Name</Field.Label>
          <Input
            id="plan-name"
            value={name}
            onValueChange={setName}
            maxLength={CANTEEN_LIMITS.planNameMax}
            placeholder="Lunch for the term"
          />
        </Field.Root>
        <div className={"slatepencil-d_grid slatepencil-grid-tc_1fr_1fr slatepencil-gap_3"}>
          <Field.Root>
            <Field.Label htmlFor="plan-slot">Pays for</Field.Label>
            <OptionSelect
              id="plan-slot"
              value={slot}
              options={SLOTS.map((one) => ({ value: one, label: SLOT_LABELS[one] }))}
              onChange={(next) => setSlot((next as Slot | null) ?? "lunch")}
            />
          </Field.Root>
          <Field.Root>
            <Field.Label htmlFor="plan-price">Price</Field.Label>
            <MoneyInput
              id="plan-price"
              label="Price"
              currency={currency}
              invalid={price !== "" && (minor === null || minor <= 0)}
              value={price}
              onValueChange={setPrice}
            />
          </Field.Root>
        </div>
        <Field.Root>
          <Field.Label>On these days</Field.Label>
          <WeekdayPicker label="Days it pays for a meal" value={weekdays} onChange={setWeekdays} />
        </Field.Root>
        <Text color="tertiary">
          One portion of one dish a day, in that meal, is paid for. A second portion is charged as
          usual.
        </Text>
      </div>
    </FormPanel>
  );
}
