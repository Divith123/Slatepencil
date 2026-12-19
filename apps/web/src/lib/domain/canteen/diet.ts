/**
 * What a person must not, or will not, eat, and whether a dish is fit for them. This is the one
 * place that decides it: the counter asks it before taking a sale, and the server asks it again
 * before recording one, so the screen and the till cannot disagree. Nothing here can be overridden
 * by whoever is serving: a dish that is not fit is not sold.
 */

/** The allergens a dish must declare. Fixed, so a spelling can never hide one. */
export const ALLERGENS = [
  "peanuts",
  "tree_nuts",
  "milk",
  "eggs",
  "gluten",
  "soy",
  "fish",
  "shellfish",
  "sesame",
  "mustard",
] as const;
export type Allergen = (typeof ALLERGENS)[number];

export const ALLERGEN_LABELS: Record<Allergen, string> = {
  peanuts: "Peanuts",
  tree_nuts: "Tree nuts",
  milk: "Milk",
  eggs: "Eggs",
  gluten: "Gluten",
  soy: "Soy",
  fish: "Fish",
  shellfish: "Shellfish",
  sesame: "Sesame",
  mustard: "Mustard",
};

/** Ways of eating a dish has to meet, for reasons of health, faith or conscience. */
export const DIETS = ["vegetarian", "vegan", "jain", "halal", "no_pork", "no_beef"] as const;
export type Diet = (typeof DIETS)[number];

export const DIET_LABELS: Record<Diet, string> = {
  vegetarian: "Vegetarian",
  vegan: "Vegan",
  jain: "Jain",
  halal: "Halal",
  no_pork: "No pork",
  no_beef: "No beef",
};

/**
 * The tags on a dish that meet each diet. A vegan dish is vegetarian, and so is a Jain one; a halal
 * dish has no pork. Nothing else is assumed: a vegetarian dish is not vegan, and a halal dish may
 * well hold beef.
 */
const MET_BY: Record<Diet, readonly Diet[]> = {
  vegetarian: ["vegetarian", "vegan", "jain"],
  vegan: ["vegan"],
  jain: ["jain"],
  halal: ["halal"],
  no_pork: ["no_pork", "halal"],
  no_beef: ["no_beef"],
};

/** A list kept to the allowed values, each once, in the order they are defined. */
export function tidyList<T extends string>(allowed: readonly T[], values: readonly string[]): T[] {
  return allowed.filter((one) => values.includes(one));
}

/** What a dish says about itself. A dish nobody has checked says nothing that can be trusted. */
export interface DishDiet {
  allergens: readonly Allergen[];
  diets: readonly Diet[];
  /** Whether someone has gone through the ingredients and set the two lists above. */
  checked: boolean;
}

/** What a person's record says they must avoid. */
export interface PersonDiet {
  allergens: readonly Allergen[];
  diets: readonly Diet[];
}

/** Why a dish cannot be served to a person. */
export type DietBlock =
  { kind: "allergen"; allergen: Allergen } | { kind: "diet"; diet: Diet } | { kind: "unchecked" };

/** Whether a record asks for anything at all. */
export const hasDietNeeds = (person: PersonDiet | null): boolean =>
  person !== null && (person.allergens.length > 0 || person.diets.length > 0);

/**
 * Everything that stops a dish being served to a person; empty when it is fit. Someone with no
 * needs on record can have anything. Someone with needs can have only a dish whose ingredients have
 * been checked, because "nobody wrote down that it has nuts" is not the same as "it has no nuts".
 */
export function dietBlocks(person: PersonDiet | null, dish: DishDiet): DietBlock[] {
  if (person === null || !hasDietNeeds(person)) return [];
  if (!dish.checked) return [{ kind: "unchecked" }];
  const blocks: DietBlock[] = [];
  for (const allergen of person.allergens) {
    if (dish.allergens.includes(allergen)) blocks.push({ kind: "allergen", allergen });
  }
  for (const diet of person.diets) {
    if (!MET_BY[diet].some((tag) => dish.diets.includes(tag))) blocks.push({ kind: "diet", diet });
  }
  return blocks;
}

const DIET_REFUSALS: Record<Diet, string> = {
  vegetarian: "is not vegetarian",
  vegan: "is not vegan",
  jain: "is not Jain",
  halal: "is not halal",
  no_pork: "is not marked as free of pork",
  no_beef: "is not marked as free of beef",
};

/** One reason in words, for the person at the counter. */
export function describeBlock(block: DietBlock): string {
  if (block.kind === "allergen") return `contains ${ALLERGEN_LABELS[block.allergen].toLowerCase()}`;
  if (block.kind === "diet") return DIET_REFUSALS[block.diet];
  return "has not had its ingredients checked";
}

/** The whole refusal as a sentence: "Peanut slice contains peanuts and is not vegan." */
export function blockSentence(dishName: string, blocks: readonly DietBlock[]): string {
  const reasons = blocks.map(describeBlock);
  const last = reasons.pop();
  if (last === undefined) return "";
  const joined = reasons.length === 0 ? last : `${reasons.join(", ")} and ${last}`;
  return `${dishName} ${joined}.`;
}
