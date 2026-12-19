import { Heading, NumberStepper, Tag, Text } from "@repo/ui";

import {
  ALLERGEN_LABELS,
  CANTEEN_LIMITS,
  DIET_LABELS,
  SLOTS,
  SLOT_LABELS,
  type ItemDto,
  type PupilDto,
} from "@/lib/domain/canteen";

import { useMoney } from "@/lib/format/currency-context";
import { soldOut, unfitReason, type Basket } from "../../_lib/basket";

/**
 * Today's menu for the counter, by meal. Every dish says what it holds. A dish that does not suit
 * the person at the counter, or has not had its ingredients checked, is shown as not for sale to
 * them, with the reason, and cannot be added; the server refuses it too.
 */
export function MenuList({
  items,
  basket,
  pupil,
  canWrite,
  onQty,
}: {
  items: readonly ItemDto[];
  basket: Basket;
  pupil: PupilDto | null;
  canWrite: boolean;
  onQty: (itemId: string, qty: number) => void;
}) {
  const money = useMoney();
  const covered = new Set(pupil?.coveredToday ?? []);

  return (
    <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_4"}>
      {SLOTS.map((slot) => {
        const dishes = items.filter((item) => item.slot === slot);
        if (dishes.length === 0) return null;
        return (
          <section key={slot} aria-label={SLOT_LABELS[slot]}>
            <Heading level={3} size="sm">
              {SLOT_LABELS[slot]}
            </Heading>
            <ul className={"slatepencil-li-s_none slatepencil-m_0 slatepencil-p_0"}>
              {dishes.map((item) => {
                const unfit = pupil ? unfitReason(pupil, item) : null;
                const out = soldOut(item);
                const blocked = unfit !== null || out;
                return (
                  <li
                    key={item.id}
                    className={
                      "slatepencil-d_flex slatepencil-ai_center slatepencil-jc_space-between slatepencil-gap_3 slatepencil-py_2 slatepencil-bd-b-w_default slatepencil-border-bottom-style_solid slatepencil-bd-c_border.color.light"
                    }
                  >
                    <div
                      className={
                        "slatepencil-min-w_0px slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_1"
                      }
                    >
                      <Text weight="medium" color={blocked ? "tertiary" : "primary"}>
                        {item.name}
                      </Text>
                      <div
                        className={
                          "slatepencil-d_flex slatepencil-flex-wrap_wrap slatepencil-gap_1"
                        }
                      >
                        {item.allergens.map((allergen) => (
                          <Tag key={allergen} color="amber">
                            {ALLERGEN_LABELS[allergen]}
                          </Tag>
                        ))}
                        {item.diets.map((diet) => (
                          <Tag key={diet} color="gray">
                            {DIET_LABELS[diet]}
                          </Tag>
                        ))}
                        {!item.checked ? <Tag color="orange">Ingredients not checked</Tag> : null}
                        {item.planMeal && covered.has(item.slot) ? (
                          <Tag color="green" weight="medium">
                            Paid by plan
                          </Tag>
                        ) : null}
                        {item.stock !== null && item.stock > 0 && item.stock <= 5 ? (
                          <Tag color="orange">{`${item.stock} left`}</Tag>
                        ) : null}
                      </div>
                      {unfit ? (
                        <Text color="danger" role="note">
                          {`Not for them: ${unfit}`}
                        </Text>
                      ) : out ? (
                        <Text color="tertiary">Sold out</Text>
                      ) : null}
                    </div>
                    <div
                      className={
                        "slatepencil-d_flex slatepencil-ai_center slatepencil-gap_3 slatepencil-flex-sh_0"
                      }
                    >
                      <Text weight="medium">{money(item.price)}</Text>
                      <NumberStepper
                        aria-label={`Portions of ${item.name}`}
                        min={0}
                        max={Math.min(CANTEEN_LIMITS.maxQty, item.stock ?? CANTEEN_LIMITS.maxQty)}
                        value={basket[item.id] ?? 0}
                        disabled={!canWrite || pupil === null || blocked}
                        onValueChange={(next) => onQty(item.id, Math.max(0, Math.trunc(next ?? 0)))}
                      />
                    </div>
                  </li>
                );
              })}
            </ul>
          </section>
        );
      })}
    </div>
  );
}
