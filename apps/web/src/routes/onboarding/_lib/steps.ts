/**
 * Ordering rule: a step may only ask for something that does not depend on an
 * answer given later. Country comes first because it sets currency, time zone,
 * address format and the terminology the later steps use. Type follows, then
 * the institution's details, then People and Configuration. Steps 8 and 9 are
 * the plan decision and the confirmation.
 */
export const STEP_SEQUENCE = [4, 2, 3, 5, 6, 7, 8, 9] as const;

export const FIRST_STEP = STEP_SEQUENCE[0];

/** The screen before `step` in the wizard, or null on the first one. */
export function previousStep(step: number): number | null {
  const index = STEP_SEQUENCE.indexOf(step as (typeof STEP_SEQUENCE)[number]);
  const previous = index > 0 ? STEP_SEQUENCE[index - 1] : undefined;
  return previous ?? null;
}

/** Whether going from `from` to `to` moves further into the wizard. */
export function isForward(from: number, to: number): boolean {
  return (
    STEP_SEQUENCE.indexOf(to as (typeof STEP_SEQUENCE)[number]) >
    STEP_SEQUENCE.indexOf(from as (typeof STEP_SEQUENCE)[number])
  );
}
