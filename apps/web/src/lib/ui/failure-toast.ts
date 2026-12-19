import { useCallback } from "react";

import { useToast } from "@repo/ui";

/** Shows why something did not work, in the person's terms, as an error toast. */
export function useFailureToast(): (failure: unknown) => void {
  const { enqueueToast } = useToast();
  return useCallback(
    (failure) =>
      enqueueToast({
        variant: "error",
        children: failure instanceof Error ? failure.message : "That did not work. Try again.",
        duration: 5000,
      }),
    [enqueueToast],
  );
}
