import { useCallback, useState } from "react";

/**
 * The counts in the strip above a paged list, kept in step with it: `refresh` reloads the list
 * and the counts after something was added or removed, `changed` puts one changed row in place
 * and counts again. A count that cannot be read keeps the last one shown.
 */
export function useListCounts<Counts, Item>({
  initial,
  fetchCounts,
  reload,
  patch,
}: {
  initial: Counts;
  fetchCounts: () => Promise<Counts>;
  reload: () => void;
  patch: (item: Item) => void;
}) {
  const [counts, setCounts] = useState(initial);

  const recount = useCallback(() => {
    fetchCounts()
      .then(setCounts)
      .catch(() => undefined);
  }, [fetchCounts]);

  const refresh = useCallback(() => {
    reload();
    recount();
  }, [reload, recount]);

  const changed = useCallback(
    (next: Item) => {
      patch(next);
      recount();
    },
    [patch, recount],
  );

  return { counts, refresh, changed };
}
