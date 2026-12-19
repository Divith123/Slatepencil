import { useState, type ComponentProps } from "react";

import { useBusy } from "@/lib/ui/busy";
import { useFailureToast } from "@/lib/ui/failure-toast";
import type { ConfirmDialog } from "../dialogs/confirm-dialog";

/**
 * The question asked before a record is removed, and what follows a yes. `ask(item)` raises it;
 * `dialog(title, body)` gives the props for the page's confirmation. A failure is shown as a toast
 * and the question stays up.
 */
export function useRemoval<T>({
  remove,
  onRemoved,
}: {
  remove: (item: T) => Promise<unknown>;
  onRemoved: (item: T) => void;
}) {
  const fail = useFailureToast();
  const [asked, setAsked] = useState<T | null>(null);
  const [busy, runBusy] = useBusy();

  async function confirm(item: T) {
    await runBusy(async () => {
      try {
        await remove(item);
        onRemoved(item);
        setAsked(null);
      } catch (failure) {
        fail(failure);
      }
    });
  }

  return {
    ask: setAsked,
    /** The props for the page's confirmation: what it asks, in terms of the record being removed. */
    dialog: (
      title: string,
      body: (item: T) => string,
      confirmLabel = "Remove",
    ): ComponentProps<typeof ConfirmDialog> => ({
      open: asked !== null,
      title,
      body: asked ? body(asked) : "",
      confirmLabel,
      tone: "danger",
      busy,
      onCancel: () => setAsked(null),
      onConfirm: () => asked && void confirm(asked),
    }),
  };
}
