import { useEffect, type RefObject } from "react";

/**
 * Pushes a value that changed outside a masked input into the mask.
 *
 * `emitted` holds the text the mask last reported through `onComplete`. A value
 * that only echoes it back from the parent is skipped, so typing is never
 * overwritten by the round trip.
 */
export function useExternalMaskValue(
  text: string,
  setValue: (value: string) => void,
  emitted: RefObject<string | null>,
): void {
  useEffect(() => {
    if (text !== emitted.current) setValue(text);
  }, [text, setValue, emitted]);
}
