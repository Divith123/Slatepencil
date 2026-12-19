import { useCallback, useTransition } from "react";

/**
 * Whether an async action is running, and the way to run one. The action is a transition, so React
 * keeps `busy` true until it settles and the page stays responsive meanwhile, with no flag to set
 * and clear by hand. A failure reaches the caller as a rejection, exactly as if it had run inline.
 */
export function useBusy() {
  const [busy, startTransition] = useTransition();

  const runBusy = useCallback(
    (action: () => Promise<void>) =>
      new Promise<void>((resolve, reject) => {
        startTransition(async () => {
          try {
            await action();
            resolve();
          } catch (failure) {
            reject(failure);
          }
        });
      }),
    [],
  );

  return [busy, runBusy] as const;
}
