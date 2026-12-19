import { useEffect, useState } from "react";

/**
 * A sheet read from the server for one exam: `null` until it arrives, with the reason when it
 * cannot. `load` must not change between renders, so pass a function defined at module level.
 * `set` replaces what was read, for a sheet that edits itself as marks are entered.
 */
export function useSheet<T>(load: (examId: string) => Promise<T>, examId: string, failure: string) {
  const [sheet, set] = useState<T | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let current = true;
    load(examId)
      .then((loaded) => {
        if (current) set(loaded);
      })
      .catch((reason: unknown) => {
        if (current) setError(reason instanceof Error ? reason.message : failure);
      });
    return () => {
      current = false;
    };
  }, [load, examId, failure]);

  return { sheet, set, error };
}
