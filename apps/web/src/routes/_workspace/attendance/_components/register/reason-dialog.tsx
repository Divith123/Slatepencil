import { useEffect, useState } from "react";

import { Button, Dialog, Input, Text } from "@repo/ui";

/**
 * Asks why marks that stood are being changed or taken back. The answer travels with the save and
 * is kept with the change for as long as the register is kept.
 */
export function ReasonDialog({
  open,
  busy,
  onSubmit,
  onClose,
}: {
  open: boolean;
  busy: boolean;
  /** Saves with the reason given; called only with a non-empty one. */
  onSubmit: (reason: string) => void;
  onClose: () => void;
}) {
  const [reason, setReason] = useState("");

  // Each opening starts empty, so a stale answer is never sent by accident.
  useEffect(() => {
    if (open) setReason("");
  }, [open]);

  return (
    <Dialog.Root open={open} onOpenChange={(next) => !next && onClose()}>
      <Dialog.Popup size="sm">
        <Dialog.Header>
          <Dialog.Title>Why is the mark being changed?</Dialog.Title>
          <Dialog.Description>
            The reason is kept with the change, beside who made it and what the mark was.
          </Dialog.Description>
        </Dialog.Header>
        <Dialog.Body>
          <Input
            value={reason}
            onValueChange={setReason}
            maxLength={200}
            placeholder="e.g. Arrived after the register was counted"
            aria-label="Reason for the change"
            onKeyDown={(event) => {
              if (event.nativeEvent.isComposing || event.nativeEvent.keyCode === 229) return;
              if (event.key === "Enter" && reason.trim() !== "" && !busy) {
                event.preventDefault();
                onSubmit(reason.trim());
              }
            }}
          />
          <Text color="tertiary">Up to 200 characters.</Text>
        </Dialog.Body>
        <Dialog.Footer>
          <Dialog.Close>Cancel</Dialog.Close>
          <Button
            variant="solid"
            color="accent"
            loading={busy}
            disabled={reason.trim() === ""}
            onClick={() => onSubmit(reason.trim())}
          >
            Save with reason
          </Button>
        </Dialog.Footer>
      </Dialog.Popup>
    </Dialog.Root>
  );
}
