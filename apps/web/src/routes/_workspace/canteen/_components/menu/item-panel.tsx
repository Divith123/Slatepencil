import { useState } from "react";

import { Button, Callout, Checkbox, Field, Input, Text } from "@repo/ui";

import {
  CANTEEN_LIMITS,
  SLOTS,
  SLOT_LABELS,
  type Allergen,
  type Diet,
  type ItemDto,
  type Slot,
} from "@/lib/domain/canteen";
import { parseMoney, toInputValue } from "@/lib/domain/money";

import { FormPanel } from "@/routes/_components/forms/frames/form-panel";
import { OptionSelect } from "@/routes/_components/forms/fields/option-select";
import { useCurrency } from "@/lib/format/currency-context";
import { lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";
import { useBusy } from "@/lib/ui/busy";
import { addItem, saveItem, setItemRetired, type ItemPayload } from "../../_lib/canteen-api";
import { allergenOptions, dietOptions } from "../../_lib/words";
import { WeekdayPicker } from "./weekday-picker";
import { MoneyInput } from "@/routes/_components/forms/fields/money-input";

/**
 * Adding a dish, or changing one. A dish says which allergens it holds and which diets it meets,
 * and whether anyone has gone through its ingredients: until someone ticks that, it is not sold to
 * anyone with a diet on record. Changing the ingredients of a dish asks for that tick again.
 */
export function ItemPanel({
  item,
  onDone,
  onClose,
}: {
  item: ItemDto | null;
  onDone: () => void;
  onClose: () => void;
}) {
  const currency = useCurrency();
  const terms = useTerms();
  const [name, setName] = useState(item?.name ?? "");
  const [slot, setSlot] = useState<Slot>(item?.slot ?? "lunch");
  const [price, setPrice] = useState(item ? toInputValue(item.price, currency) : "");
  const [allergens, setAllergens] = useState<Allergen[]>(item?.allergens ?? []);
  const [diets, setDiets] = useState<Diet[]>(item?.diets ?? []);
  const [checked, setChecked] = useState(item?.checked ?? false);
  const [planMeal, setPlanMeal] = useState(item?.planMeal ?? false);
  const [available, setAvailable] = useState(item?.available ?? true);
  const [weekdays, setWeekdays] = useState<number | null>(item?.weekdays ?? null);
  const [stock, setStock] = useState(item?.stock === null || !item ? "" : String(item.stock));
  const [busy, runBusy] = useBusy();
  const [error, setError] = useState<string | null>(null);

  const minor = parseMoney(price, currency);
  const counted = stock.trim() !== "";
  const stockNumber = Number(stock);
  const stockOk = !counted || (Number.isInteger(stockNumber) && stockNumber >= 0);
  const ready = name.trim() !== "" && minor !== null && minor >= 0 && stockOk;
  const retired = item?.retired === true;

  /** The ingredients changed, so whoever saves has to say again that they have been checked. */
  function changeIngredients(change: () => void) {
    change();
    setChecked(false);
  }

  async function save() {
    if (minor === null) return;
    const payload: ItemPayload = {
      name: name.trim(),
      slot,
      price: minor,
      allergens,
      diets,
      checked,
      planMeal,
      available,
      weekdays: weekdays ?? undefined,
      stock: counted ? stockNumber : undefined,
    };
    await runBusy(async () => {
      setError(null);
      try {
        if (item) await saveItem(item.id, payload);
        else await addItem(payload);
        onDone();
      } catch (failure) {
        setError(failure instanceof Error ? failure.message : "That dish could not be saved.");
      }
    });
  }

  async function retire(next: boolean) {
    if (!item) return;
    await runBusy(async () => {
      setError(null);
      try {
        await setItemRetired(item.id, next);
        onDone();
      } catch (failure) {
        setError(failure instanceof Error ? failure.message : "That could not be done.");
      }
    });
  }

  return (
    <FormPanel
      title={item ? "Dish" : "Add a dish"}
      submitLabel={item ? "Save" : "Add dish"}
      busy={busy}
      submitDisabled={!ready}
      error={error}
      secondary={
        item ? (
          <Button type="button" disabled={busy} onClick={() => void retire(!retired)}>
            {retired ? "Bring back" : "Take off the menu"}
          </Button>
        ) : undefined
      }
      onSubmit={() => void save()}
      onClose={onClose}
    >
      <div
        className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_3 slatepencil-p_3"}
      >
        <Field.Root>
          <Field.Label htmlFor="item-name">Name</Field.Label>
          <Input
            id="item-name"
            value={name}
            onValueChange={setName}
            maxLength={CANTEEN_LIMITS.itemNameMax}
          />
        </Field.Root>
        <div className={"slatepencil-d_grid slatepencil-grid-tc_1fr_1fr slatepencil-gap_3"}>
          <Field.Root>
            <Field.Label htmlFor="item-slot">Served at</Field.Label>
            <OptionSelect
              id="item-slot"
              value={slot}
              options={SLOTS.map((one) => ({ value: one, label: SLOT_LABELS[one] }))}
              onChange={(next) => setSlot((next as Slot | null) ?? "lunch")}
            />
          </Field.Root>
          <Field.Root>
            <Field.Label htmlFor="item-price">Price</Field.Label>
            <MoneyInput
              id="item-price"
              label="Price"
              currency={currency}
              invalid={price !== "" && minor === null}
              value={price}
              onValueChange={setPrice}
            />
          </Field.Root>
        </div>

        <Field.Root>
          <Field.Label>Allergens it holds</Field.Label>
          <Checkbox.Group
            aria-label="Allergens it holds"
            options={allergenOptions}
            value={allergens}
            onValueChange={(next) => changeIngredients(() => setAllergens(next as Allergen[]))}
          />
        </Field.Root>
        <Field.Root>
          <Field.Label>Diets it meets</Field.Label>
          <Checkbox.Group
            aria-label="Diets it meets"
            options={dietOptions}
            value={diets}
            onValueChange={(next) => changeIngredients(() => setDiets(next as Diet[]))}
          />
        </Field.Root>
        <Checkbox size="md" variant="soft" checked={checked} onCheckedChange={setChecked}>
          I have gone through the ingredients and the two lists above are right
        </Checkbox>
        {!checked ? (
          <Callout
            variant="warning"
            width="full"
            title="Not sold to anyone with a diet on record"
            description={`Until the ingredients are checked, this dish is kept from every ${lower(terms.person.one)} who has an allergy or a diet.`}
          />
        ) : null}

        <Field.Root>
          <Field.Label>On these days</Field.Label>
          <WeekdayPicker label="Days it is served" value={weekdays} onChange={setWeekdays} />
        </Field.Root>
        <Field.Root>
          <Field.Label htmlFor="item-stock">Portions left (optional)</Field.Label>
          <Input
            id="item-stock"
            inputMode="numeric"
            value={stock}
            aria-invalid={!stockOk || undefined}
            onValueChange={setStock}
            maxLength={6}
            placeholder="Not counted"
          />
          <Text color="tertiary">When counted, the dish stops selling at none.</Text>
        </Field.Root>
        <Checkbox size="md" variant="soft" checked={planMeal} onCheckedChange={setPlanMeal}>
          A meal plan can pay for this dish
        </Checkbox>
        <Checkbox size="md" variant="soft" checked={available} onCheckedChange={setAvailable}>
          On sale
        </Checkbox>
      </div>
    </FormPanel>
  );
}
