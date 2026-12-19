import { useEffect, useState } from "react";

import { Button, Dialog, Field, Text, Textarea } from "@repo/ui";

/**
 * Asks for the words that go with a decision: why something is declined or taken back, or an
 * optional note with an approval. The note is kept with the decision.
 */
export function NoteDialog({
  open,
  busy,
  title,
  description,
  label,
  required,
  confirmLabel,
  tone = "accent",
  maxLength = 300,
  onSubmit,
  onClose,
}: {
  open: boolean;
  busy: boolean;
  title: string;
  description: string;
  label: string;
  /** Whether the decision cannot be made without a note. */
  required: boolean;
  confirmLabel: string;
  tone?: "accent" | "danger";
  /** The most characters the note may have. */
  maxLength?: number;
  onSubmit: (note: string) => void;
  onClose: () => void;
}) {
  const [note, setNote] = useState("");

  // Each opening starts empty, so an old note is never sent by accident.
  useEffect(() => {
    if (open) setNote("");
  }, [open]);

  return (
    <Dialog.Root open={open} onOpenChange={(next) => !next && !busy && onClose()}>
      <Dialog.Popup size="sm">
        <Dialog.Header>
          <Dialog.Title>{title}</Dialog.Title>
          <Dialog.Description>{description}</Dialog.Description>
        </Dialog.Header>
        <Dialog.Body>
          <Field.Root>
            <Field.Label htmlFor="scholarship-note">{label}</Field.Label>
            <Textarea
              id="scholarship-note"
              resize="auto"
              maxRows={6}
              maxLength={maxLength}
              value={note}
              onValueChange={setNote}
            />
          </Field.Root>
          <Text color="tertiary">{`Up to ${maxLength} characters.`}</Text>
        </Dialog.Body>
        <Dialog.Footer>
          <Dialog.Close>Cancel</Dialog.Close>
          <Button
            variant="solid"
            color={tone === "danger" ? "danger" : "accent"}
            loading={busy}
            disabled={required && note.trim().length < 3}
            onClick={() => onSubmit(note.trim())}
          >
            {confirmLabel}
          </Button>
        </Dialog.Footer>
      </Dialog.Popup>
    </Dialog.Root>
  );
}
