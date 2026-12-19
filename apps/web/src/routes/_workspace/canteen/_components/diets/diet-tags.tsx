import { Tag } from "@repo/ui";

import { ALLERGEN_LABELS, DIET_LABELS, type Allergen, type Diet } from "@/lib/domain/canteen";

/**
 * What someone must not eat, in red, and the diets they follow, in grey. Red is for the things
 * that can hurt: it is never used for anything else on the counter.
 */
export function DietTags({
  allergens,
  diets,
}: {
  allergens: readonly Allergen[];
  diets: readonly Diet[];
}) {
  return (
    <>
      {allergens.map((allergen) => (
        <Tag key={allergen} color="red" weight="medium">
          {`No ${ALLERGEN_LABELS[allergen].toLowerCase()}`}
        </Tag>
      ))}
      {diets.map((diet) => (
        <Tag key={diet} color="gray">
          {DIET_LABELS[diet]}
        </Tag>
      ))}
    </>
  );
}
