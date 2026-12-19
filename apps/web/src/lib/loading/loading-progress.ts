export const SHOW_AFTER_MS = 1000;
export const FINISH_HOLD_MS = 350;
export const FADE_MS = 200;
/** Below 100: only the end of the load, which has no known length, may take the bar to 100. */
export const CEILING = 92;
const EASE_MS = 3000;

export function loadingProgress(elapsedMs: number): number {
  if (elapsedMs <= 0) return 0;
  return Math.min(CEILING, Math.round(CEILING * (1 - Math.exp(-elapsedMs / EASE_MS))));
}
