import { useState, type ComponentProps } from "react";
import { useRouter } from "@/lib/nav";

import { useToast } from "@repo/ui";

import { useBusy } from "@/lib/ui/busy";
import { useFailureToast } from "@/lib/ui/failure-toast";
import type { ConfirmDialog } from "../../dialogs/confirm-dialog";

/**
 * The question asked before rows of a list are deleted, and what follows a yes: the rows go, a
 * toast says so, the page learns of it. `ask(ids)` raises the question; a failure is shown as a
 * toast and the question stays up. `dialog(title, body)` gives the props for the page's confirmation.
 */
export function useListRemoval({
  remove,
  onRemoved,
  success,
}: {
  remove: (ids: string[]) => Promise<void>;
  /** The page takes the rows out of its list, its ticks and its open panel. */
  onRemoved: (ids: string[]) => void;
  /** The toast: "3 students deleted". */
  success: (count: number) => string;
}) {
  const router = useRouter();
  const fail = useFailureToast();
  const { enqueueToast } = useToast();
  const [asking, setAsking] = useState<string[] | null>(null);
  const [busy, runBusy] = useBusy();

  async function confirm() {
    if (!asking) return;
    await runBusy(async () => {
      try {
        await remove(asking);
        onRemoved(asking);
        enqueueToast({ variant: "success", children: success(asking.length), duration: 2000 });
        setAsking(null);
        router.refresh();
      } catch (failure) {
        fail(failure);
      }
    });
  }

  return {
    asking,
    ask: setAsking,
    busy,
    confirm,
    cancel: () => setAsking(null),
    dialog: (title: string, body: string): ComponentProps<typeof ConfirmDialog> => ({
      open: asking !== null,
      title,
      body,
      confirmLabel: "Delete",
      tone: "danger",
      busy,
      onCancel: () => setAsking(null),
      onConfirm: () => void confirm(),
    }),
  };
}
