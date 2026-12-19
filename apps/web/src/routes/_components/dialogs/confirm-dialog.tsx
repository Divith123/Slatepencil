import type { ReactNode } from "react";
import { AlertDialog, Button, useDialogDismiss } from "@repo/ui";

interface ConfirmDialogProps {
  open: boolean;
  title: string;
  body: ReactNode;
  confirmLabel: string;
  tone?: "accent" | "danger";
  busy?: boolean;
  /** Holds the confirm button back, for example until a required reason is typed. */
  confirmDisabled?: boolean;
  onConfirm: () => void;
  onCancel: () => void;
}

export function ConfirmDialog({
  open,
  title,
  body,
  confirmLabel,
  tone = "accent",
  busy = false,
  confirmDisabled = false,
  onConfirm,
  onCancel,
}: ConfirmDialogProps) {
  const dismiss = useDialogDismiss(open, onCancel, busy);
  return (
    <AlertDialog.Root {...dismiss}>
      <AlertDialog.Popup size="md">
        <AlertDialog.Header>
          <AlertDialog.Title>{title}</AlertDialog.Title>
        </AlertDialog.Header>
        <AlertDialog.Body>
          <AlertDialog.Description render={<div />}>{body}</AlertDialog.Description>
        </AlertDialog.Body>
        <AlertDialog.Footer>
          <AlertDialog.Close render={<Button disabled={busy} type="button" />}>
            Cancel
          </AlertDialog.Close>
          <Button
            loading={busy}
            disabled={confirmDisabled}
            onClick={onConfirm}
            type="button"
            variant="solid"
            color={tone === "danger" ? "danger" : "accent"}
          >
            {confirmLabel}
          </Button>
        </AlertDialog.Footer>
      </AlertDialog.Popup>
    </AlertDialog.Root>
  );
}
