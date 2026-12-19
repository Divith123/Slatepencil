import { useCallback, useSyncExternalStore } from "react";

import { readStored, subscribeToStore, writeStored } from "./local-store";

/** What was kept, if it is one of the allowed choices; otherwise the fallback. */
export function choiceOf<T extends string>(
  kept: string | null,
  allowed: readonly T[],
  fallback: T,
): T {
  return allowed.find((choice) => choice === kept) ?? fallback;
}

/**
 * A choice this browser remembers, such as which view of a list was last used. Until the page is
 * in the browser it is the fallback, so what the server draws and what the first paint shows agree.
 */
export function useStoredChoice<T extends string>(
  key: string,
  allowed: readonly T[],
  fallback: T,
): [T, (next: T) => void] {
  const kept = useSyncExternalStore(
    subscribeToStore,
    () => readStored(key),
    () => null,
  );
  const set = useCallback((next: T) => writeStored(key, next), [key]);
  return [choiceOf(kept, allowed, fallback), set];
}
