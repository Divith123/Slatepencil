import { useCallback, useState } from "react";

import { useEscapeToClose, useLastValue } from "@/lib/lists/record-list";

/**
 * The register panel of a list that asks before unsaved marks are thrown away: which row is open,
 * whether the panel holds edits, and the "Discard changes?" confirmation an action waits behind.
 * Anything that would drop the panel goes through `guarded`.
 */
export function useUnsavedPanel<T>() {
  const [open, setOpen] = useState<T | null>(null);
  const [dirty, setDirty] = useState(false);
  const [waiting, setWaiting] = useState<(() => void) | null>(null);
  const shown = useLastValue(open);

  const guarded = useCallback(
    (action: () => void) => {
      if (dirty) setWaiting(() => action);
      else action();
    },
    [dirty],
  );
  const closePanel = useCallback(() => guarded(() => setOpen(null)), [guarded]);
  useEscapeToClose(open !== null, closePanel);

  const confirm = {
    open: waiting !== null,
    title: "Discard changes?",
    body: "The attendance you marked has not been saved.",
    confirmLabel: "Discard",
    tone: "danger" as const,
    onCancel: () => setWaiting(null),
    onConfirm: () => {
      const action = waiting;
      setWaiting(null);
      setDirty(false);
      action?.();
    },
  };

  return { open, setOpen, shown, setDirty, guarded, closePanel, confirm };
}
