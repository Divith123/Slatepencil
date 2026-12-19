import { useEffect, useState } from "react";

import { QUESTION_LIMITS } from "@/lib/domain/questions";
import { Button, Dialog, Field, Text, Textarea } from "@repo/ui";

/** Asks what the writer should change before a version in review is sent back to them. */
export function ReturnDialog({
  open,
  busy,
  onSubmit,
  onClose,
}: {
  open: boolean;
  busy: boolean;
  /** Sends it back with the note; called only with a non-empty one. */
  onSubmit: (note: string) => void;
  onClose: () => void;
}) {
  const [note, setNote] = useState("");

  // Each opening starts empty, so an old note is never sent by accident.
  useEffect(() => {
    if (open) setNote("");
  }, [open]);

  return (
    <Dialog.Root open={open} onOpenChange={(next) => !next && onClose()}>
      <Dialog.Popup size="sm">
        <Dialog.Header>
          <Dialog.Title>Send it back</Dialog.Title>
          <Dialog.Description>
            The writer sees your note on the draft and can send it for review again.
          </Dialog.Description>
        </Dialog.Header>
        <Dialog.Body>
          <Field.Root>
            <Field.Label htmlFor="return-note">What should change?</Field.Label>
            <Textarea
              id="return-note"
              resize="auto"
              maxRows={6}
              maxLength={QUESTION_LIMITS.note}
              value={note}
              onValueChange={setNote}
            />
          </Field.Root>
          <Text color="tertiary">{`Up to ${QUESTION_LIMITS.note} characters.`}</Text>
        </Dialog.Body>
        <Dialog.Footer>
          <Dialog.Close>Cancel</Dialog.Close>
          <Button
            variant="solid"
            color="accent"
            loading={busy}
            disabled={note.trim() === ""}
            onClick={() => onSubmit(note.trim())}
          >
            Send back
          </Button>
        </Dialog.Footer>
      </Dialog.Popup>
    </Dialog.Root>
  );
}
