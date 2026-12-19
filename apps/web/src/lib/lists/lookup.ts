import { useEffect, useState } from "react";

const TYPING_PAUSE_MS = 200;

/**
 * What a picker shows for the text typed into its search box. The lookup waits for a pause in
 * typing, a newer search cancels the one still in flight, and a lookup that fails leaves the last
 * results on screen. `lookup` must not change between renders, so define it at module level or
 * memoize it. While `enabled` is false nothing is asked and the results stay as they were.
 */
export function useLookup<T>(
  search: string,
  lookup: (search: string, signal: AbortSignal) => Promise<T>,
  initial: T,
  enabled = true,
): T {
  const [found, setFound] = useState(initial);
  useEffect(() => {
    if (!enabled) return;
    const controller = new AbortController();
    const timer = setTimeout(() => {
      lookup(search, controller.signal)
        .then((result) => {
          if (!controller.signal.aborted) setFound(result);
        })
        .catch(() => undefined);
    }, TYPING_PAUSE_MS);
    return () => {
      clearTimeout(timer);
      controller.abort();
    };
  }, [search, lookup, enabled]);
  return found;
}
