import type { ReactNode } from "react";

import { Button, Dialog, Text, useDialogDismiss } from "@repo/ui";

/**
 * A short form in a dialog: a title, the fields in the middle, and Cancel and the submit button
 * at the bottom. Say why a submit was refused with `error`.
 */
export function FormDialog({
  title,
  description,
  submitLabel,
  open,
  busy,
  submitDisabled = false,
  error,
  onSubmit,
  onClose,
  children,
}: {
  title: string;
  description?: string;
  submitLabel: string;
  open: boolean;
  busy: boolean;
  submitDisabled?: boolean;
  error?: string | null;
  onSubmit: () => void;
  onClose: () => void;
  children: ReactNode;
}) {
  const dismiss = useDialogDismiss(open, onClose, busy);
  return (
    <Dialog.Root {...dismiss}>
      <Dialog.Popup
        size="md"
        render={
          <form
            onSubmit={(event) => {
              event.preventDefault();
              if (!busy && !submitDisabled) onSubmit();
            }}
            noValidate
          />
        }
      >
        <Dialog.Header>
          <Dialog.Title>{title}</Dialog.Title>
          {description ? <Dialog.Description>{description}</Dialog.Description> : null}
        </Dialog.Header>
        <Dialog.Body>{children}</Dialog.Body>
        {error ? (
          <Text
            color="danger"
            role="alert"
            className={"slatepencil-px_6 slatepencil-pb_4 slatepencil-flex-sh_0"}
          >
            {error}
          </Text>
        ) : null}
        <Dialog.Footer>
          <Dialog.Close disabled={busy}>Cancel</Dialog.Close>
          <Button
            type="submit"
            variant="solid"
            color="accent"
            loading={busy}
            disabled={submitDisabled}
          >
            {submitLabel}
          </Button>
        </Dialog.Footer>
      </Dialog.Popup>
    </Dialog.Root>
  );
}
