import { useEffect, useState, useSyncExternalStore } from "react";
import { Button, Dialog, Text } from "@repo/ui";

import { isTabStale, markTabStale, subscribeToStaleTab } from "@/lib/api/client";
import { useWorkspaces } from "@/lib/workspace/list";
import {
  activateWorkspace,
  agreeWithShownWorkspace,
  chosenWorkspace,
  isSwitching,
} from "@/lib/workspace/switch";
import { useBusy } from "@/lib/ui/busy";

/**
 * Stops a tab from working in an institution the account has left. The account works in one
 * institution at a time, so switching in one tab makes every other tab stale: it would still show
 * the old institution while its edits went, or were refused, somewhere else. This notices that,
 * either because the browser's choice changed or because the API refused a call, and asks which
 * institution to keep.
 */
export function StaleTabGuard() {
  const shown = useWorkspaces().find((item) => item.active);
  const shownId = shown?.workspaceId;
  const stale = useSyncExternalStore(subscribeToStaleTab, isTabStale, () => false);
  const [busy, runBusy] = useBusy();
  const [failed, setFailed] = useState(false);

  useEffect(() => {
    if (shownId === undefined) return;
    const look = () => {
      const chosen = chosenWorkspace();
      if (chosen !== null && chosen !== shownId && !isSwitching()) markTabStale();
    };
    agreeWithShownWorkspace(shownId);
    window.addEventListener("focus", look);
    window.addEventListener("pageshow", look);
    document.addEventListener("visibilitychange", look);
    return () => {
      window.removeEventListener("focus", look);
      window.removeEventListener("pageshow", look);
      document.removeEventListener("visibilitychange", look);
    };
  }, [shownId]);

  if (!shown) return null;

  async function stay() {
    if (!shown) return;
    setFailed(false);
    await runBusy(async () => {
      try {
        await activateWorkspace(shown.workspaceId);
        window.location.assign("/dashboard");
      } catch {
        setFailed(true);
      }
    });
  }

  return (
    <Dialog.Root open={stale} onOpenChange={() => undefined} disablePointerDismissal>
      <Dialog.Popup size="md">
        <Dialog.Header>
          <Dialog.Title>You changed institution in another tab</Dialog.Title>
        </Dialog.Header>
        <Dialog.Body>
          <Text color="secondary" render={<div />}>
            This tab still shows {shown.name}, but your account is now working somewhere else.
            Nothing here will be saved until you choose one.
            {failed ? " That could not be done just now; try again." : ""}
          </Text>
        </Dialog.Body>
        <Dialog.Footer>
          <Button disabled={busy} onClick={() => void stay()} type="button">
            Keep working in {shown.name}
          </Button>
          <Button
            disabled={busy}
            onClick={() => window.location.assign("/dashboard")}
            type="button"
            variant="solid"
            color="accent"
          >
            Open the one I switched to
          </Button>
        </Dialog.Footer>
      </Dialog.Popup>
    </Dialog.Root>
  );
}
