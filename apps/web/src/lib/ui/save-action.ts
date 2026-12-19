import { useCallback, useState } from "react";

import { useBusy } from "./busy";

/**
 * Running a save from a panel: whether it is running, the words of why it failed, and the way to
 * run one. A failure puts its own message, or `fallback`, where the panel shows it; success is the
 * caller's to follow up, by closing the panel or reading the list again.
 */
export function useSaveAction() {
  const [busy, runBusy] = useBusy();
  const [error, setError] = useState<string | null>(null);

  const run = useCallback(
    <T>(action: () => Promise<T>, fallback: string, then: (result: T) => void) =>
      runBusy(async () => {
        setError(null);
        try {
          then(await action());
        } catch (failure) {
          setError(failure instanceof Error ? failure.message : fallback);
        }
      }),
    [runBusy],
  );

  return { busy, error, setError, run };
}
