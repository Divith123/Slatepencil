import {
  dietBlocks,
  priceLines,
  blockSentence,
  type DietBlock,
  type ItemDto,
  type OrderLineInput,
  type PricedOrder,
  type PupilDto,
} from "@/lib/domain/canteen";

/** What is being ordered: the number of portions of each dish, by dish id. Zero is never kept. */
export type Basket = Readonly<Record<string, number>>;

/** The basket with one dish set to a number of portions; none takes it out. */
export function withQty(basket: Basket, itemId: string, qty: number): Basket {
  const { [itemId]: _gone, ...rest } = basket;
  return qty > 0 ? { ...rest, [itemId]: qty } : rest;
}

/** The dishes in the basket, in the order the menu lists them. */
export function basketLines(basket: Basket, items: readonly ItemDto[]): OrderLineInput[] {
  return items.flatMap((item) => {
    const qty = basket[item.id] ?? 0;
    return qty > 0
      ? [
          {
            itemId: item.id,
            name: item.name,
            slot: item.slot,
            unitPrice: item.price,
            qty,
            planMeal: item.planMeal,
          },
        ]
      : [];
  });
}

/**
 * What the basket costs this student today: the meals a plan has already paid for come off. The
 * server prices the order again, so this is the figure shown, never the figure charged.
 */
export function priceBasket(
  basket: Basket,
  items: readonly ItemDto[],
  pupil: Pick<PupilDto, "coveredToday">,
  day: string,
): PricedOrder {
  const covers = pupil.coveredToday.map((slot) => ({
    enrolmentId: slot,
    slot,
    fromDay: day,
    toDay: day,
    weekdays: null,
  }));
  return priceLines(basketLines(basket, items), covers, day, []);
}

/** Why a dish cannot be sold to this student, in a sentence; null when it can. */
export function unfitReason(
  pupil: Pick<PupilDto, "allergens" | "diets">,
  item: ItemDto,
): string | null {
  const blocks: DietBlock[] = dietBlocks(pupil, {
    allergens: item.allergens,
    diets: item.diets,
    checked: item.checked,
  });
  return blocks.length === 0 ? null : blockSentence(item.name, blocks);
}

/** Whether a dish has run out. A dish that is not counted never has. */
export const soldOut = (item: ItemDto): boolean => item.stock !== null && item.stock <= 0;
