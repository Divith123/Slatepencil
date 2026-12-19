import type { SchoolStage, StageId } from "@/lib/institution";
import type { ThemeColor } from "@repo/ui";

import type { Terms } from "@/lib/institution/terms";

export interface Stage {
  id: StageId;
  /** What this institution's country calls the stage: "Primary", "Elementary", "Sixth form". */
  label: string;
  color: ThemeColor;
  /** The years in it, as its country names them: "Year 1", "Primary 1", "JSS 1". */
  years: readonly string[];
}

/** The colour of a stage means the same in every country. */
const COLORS: Record<StageId, ThemeColor> = {
  "pre-primary": "orange",
  primary: "pink",
  middle: "green",
  secondary: "purple",
  "senior-secondary": "turquoise",
};

const ALL: readonly StageId[] = [
  "pre-primary",
  "primary",
  "middle",
  "secondary",
  "senior-secondary",
];

/** Labels for a stage a class was put in that this institution's country does not run. */
const PLAIN: Record<StageId, string> = {
  "pre-primary": "Pre-primary",
  primary: "Primary",
  middle: "Middle",
  secondary: "Secondary",
  "senior-secondary": "Senior secondary",
};

const toStage = (stage: SchoolStage): Stage => ({ ...stage, color: COLORS[stage.id] });

/** The stages this institution runs, in the order a child moves through them, in its words. */
export const stagesOf = (terms: Pick<Terms, "schoolStages">): Stage[] =>
  terms.schoolStages.map(toStage);

/** One stage by its id, in the institution's words; a stage its country does not run reads plainly. */
export function findStage(
  id: string | null,
  terms: Pick<Terms, "schoolStages">,
): Stage | undefined {
  const known = ALL.find((stage) => stage === id);
  if (!known) return undefined;
  const own = terms.schoolStages.find((stage) => stage.id === known);
  return own ? toStage(own) : { id: known, label: PLAIN[known], color: COLORS[known], years: [] };
}

/**
 * Every stage a class can be filed under, the institution's own first: for lists and filters, so a
 * class put in a stage before the institution changed its answers is still found.
 */
export function stageChoices(terms: Pick<Terms, "schoolStages">): Stage[] {
  const own = stagesOf(terms);
  const rest = ALL.filter((id) => !own.some((stage) => stage.id === id)).map(
    (id) => findStage(id, terms) as Stage,
  );
  return [...own, ...rest];
}
