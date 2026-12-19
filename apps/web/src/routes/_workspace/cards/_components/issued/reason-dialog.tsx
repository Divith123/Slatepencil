import { useEffect, useState } from "react";

import { Button, Dialog, Field, Text, Textarea } from "@repo/ui";

import { CARD_LIMITS, REVOKE_LABELS, REVOKE_REASONS, type RevokeReason } from "@/lib/domain/cards";

import { OptionSelect } from "@/routes/_components/forms/fields/option-select";

/**
 * Asks why a card is being withdrawn, or replaced. The reason is kept with the card and is the
 * wording the person at a door is shown, so it has to be one of the fixed reasons; "another
 * reason" asks for a few words of its own.
 */
export function ReasonDialog({
  open,
  busy,
  title,
  description,
  confirmLabel,
  reasons = REVOKE_REASONS,
  error,
  onSubmit,
  onClose,
}: {
  open: boolean;
  busy: boolean;
  title: string;
  description: string;
  confirmLabel: string;
  reasons?: readonly RevokeReason[];
  error: string | null;
  onSubmit: (reason: RevokeReason, note: string) => void;
  onClose: () => void;
}) {
  const [reason, setReason] = useState<RevokeReason | null>(null);
  const [note, setNote] = useState("");

  useEffect(() => {
    if (open) {
      setReason(null);
      setNote("");
    }
  }, [open]);

  const ready = reason !== null && (reason !== "other" || note.trim().length >= 3);

  return (
    <Dialog.Root
      open={open}
      onOpenChange={(next) => !next && !busy && onClose()}
      disablePointerDismissal
    >
      <Dialog.Popup size="sm">
        <Dialog.Header>
          <Dialog.Title>{title}</Dialog.Title>
          <Dialog.Description>{description}</Dialog.Description>
        </Dialog.Header>
        <Dialog.Body>
          <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_3"}>
            <Field.Root>
              <Field.Label htmlFor="card-reason">Why</Field.Label>
              <OptionSelect
                id="card-reason"
                value={reason}
                placeholder="Choose a reason"
                options={reasons.map((one) => ({ value: one, label: REVOKE_LABELS[one] }))}
                onChange={(next) => setReason(next as RevokeReason | null)}
              />
            </Field.Root>
            <Field.Root>
              <Field.Label htmlFor="card-note">
                {reason === "other" ? "Say why" : "Note (optional)"}
              </Field.Label>
              <Textarea
                id="card-note"
                resize="auto"
                maxRows={4}
                maxLength={CARD_LIMITS.noteMax}
                value={note}
                onValueChange={setNote}
              />
            </Field.Root>
            {error ? (
              <Text color="danger" role="alert">
                {error}
              </Text>
            ) : null}
          </div>
        </Dialog.Body>
        <Dialog.Footer>
          <Dialog.Close>Cancel</Dialog.Close>
          <Button
            variant="solid"
            color="danger"
            loading={busy}
            disabled={!ready}
            onClick={() => reason && onSubmit(reason, note.trim())}
          >
            {confirmLabel}
          </Button>
        </Dialog.Footer>
      </Dialog.Popup>
    </Dialog.Root>
  );
}
