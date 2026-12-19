/** `value` held between `min` and `max` and rounded: a size that follows the screen within limits. */
export function clamp(value: number, min: number, max: number): number {
  return Math.round(Math.min(Math.max(value, min), max));
}
