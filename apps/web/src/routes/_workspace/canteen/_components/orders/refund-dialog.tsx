import { useEffect, useState } from "react";

import { Button, Checkbox, Dialog, Field, Text, Textarea } from "@repo/ui";

import { CANTEEN_LIMITS } from "@/lib/domain/canteen";

/**
 * Giving an order back. The reason is required and kept with the refund, and the portions go back
 * on the shelf unless the food was served: ticking that off is the one choice the person makes.
 */
export function RefundDialog({
  open,
  busy,
  orderLabel,
  amountLabel,
  error,
  onSubmit,
  onClose,
}: {
  open: boolean;
  busy: boolean;
  orderLabel: string;
  amountLabel: string;
  error: string | null;
  onSubmit: (reason: string, restock: boolean) => void;
  onClose: () => void;
}) {
  const [reason, setReason] = useState("");
  const [restock, setRestock] = useState(true);

  useEffect(() => {
    if (open) {
      setReason("");
      setRestock(true);
    }
  }, [open]);

  return (
    <Dialog.Root
      open={open}
      onOpenChange={(next) => !next && !busy && onClose()}
      disablePointerDismissal
    >
      <Dialog.Popup size="sm">
        <Dialog.Header>
          <Dialog.Title>{`Refund ${orderLabel}`}</Dialog.Title>
          <Dialog.Description>
            {amountLabel === ""
              ? "This order cost nothing, so no money moves. The meal a plan paid for is given back."
              : `${amountLabel} goes back into the wallet. An order is refunded once and in full.`}
          </Dialog.Description>
        </Dialog.Header>
        <Dialog.Body>
          <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_3"}>
            <Field.Root>
              <Field.Label htmlFor="refund-reason">Why it is being refunded</Field.Label>
              <Textarea
                id="refund-reason"
                resize="auto"
                maxRows={5}
                maxLength={CANTEEN_LIMITS.noteMax}
                value={reason}
                onValueChange={setReason}
              />
            </Field.Root>
            <Checkbox size="md" variant="soft" checked={restock} onCheckedChange={setRestock}>
              Put the portions back on the shelf
            </Checkbox>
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
            disabled={reason.trim().length < 3}
            onClick={() => onSubmit(reason.trim(), restock)}
          >
            Refund
          </Button>
        </Dialog.Footer>
      </Dialog.Popup>
    </Dialog.Root>
  );
}
