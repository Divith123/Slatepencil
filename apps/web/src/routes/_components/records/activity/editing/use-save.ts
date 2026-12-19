import { useState } from "react";

import { useBusy } from "@/lib/ui/busy";

/**
 * Runs a save and keeps the state a form needs around it: busy while it runs, and the reason when
 * it fails, which the form shows and which clears as soon as the person edits again.
 */
export function useSave() {
  const [busy, runBusy] = useBusy();
  const [error, setError] = useState<string | null>(null);

  async function run(action: () => Promise<void>): Promise<boolean> {
    setError(null);
    let saved = false;
    await runBusy(async () => {
      try {
        await action();
        saved = true;
      } catch (failure) {
        setError(failure instanceof Error ? failure.message : "That did not work. Try again.");
      }
    });
    return saved;
  }

  return { busy, error, run, clear: () => setError(null) };
}
