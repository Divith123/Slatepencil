"use client";

import { useEffect, useState } from "react";
import { usePresence } from "motion/react";

export function useDialogDismiss(open: boolean, onDismiss: () => void, disabled = false) {
  const [closing, setClosing] = useState(false);
  const [finished, setFinished] = useState(false);
  const [present, safeToRemove] = usePresence();

  useEffect(() => {
    if (!open) setClosing(false);
    if (open && present && !closing) setFinished(false);
    if (!present && finished) safeToRemove?.();
  }, [open, present, closing, finished, safeToRemove]);

  return {
    open: open && !closing && present,
    onOpenChange: (next: boolean) => {
      if (!disabled) {
        setFinished(false);
        setClosing(!next);
      }
    },
    onOpenChangeComplete: (next: boolean) => {
      if (!next) {
        setFinished(true);
        if (!present) safeToRemove?.();
        if (closing) {
          onDismiss();
        }
      }
    },
  };
}
