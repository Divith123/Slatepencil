import { useCallback, useRef, useState } from "react";

/**
 * A list that is read again whenever the person picks something else. A reply that arrives after
 * a newer pick is dropped, so a slow answer can never replace a fast one.
 */
export function useLoadedList<T>(initial: T[], failure: string) {
  const [items, setItems] = useState(initial);
  const [error, setError] = useState<string | null>(null);
  const latest = useRef(0);

  const load = useCallback(
    async (read: () => Promise<T[]>) => {
      const ticket = ++latest.current;
      try {
        const next = await read();
        if (ticket !== latest.current) return;
        setItems(next);
        setError(null);
      } catch (cause) {
        if (ticket === latest.current) {
          setError(cause instanceof Error ? cause.message : failure);
        }
      }
    },
    [failure],
  );

  return { items, setItems, error, load };
}
