import { useToast } from "@repo/ui";

import { useFailureToast } from "@/lib/ui/failure-toast";
import { useBusy } from "@/lib/ui/busy";

/** The sizes and formats the server takes, said where the picture is chosen. */
export const PICTURE_ACCEPT = "image/png,image/jpeg,image/webp";
export const PICTURE_MAX_BYTES = 1024 * 1024;

/**
 * One action at a time: the control spins while it runs, a refusal is said in its own words, and
 * a success is a toast. Answers whether the action went through.
 */
export function useSaving() {
  const fail = useFailureToast();
  const { enqueueToast } = useToast();
  const [busy, runBusy] = useBusy();

  async function save(action: () => Promise<void>, success: string): Promise<boolean> {
    let saved = false;
    await runBusy(async () => {
      try {
        await action();
        enqueueToast({ variant: "success", children: success, duration: 2500 });
        saved = true;
      } catch (failure) {
        fail(failure);
      }
    });
    return saved;
  }

  return { busy, save };
}
