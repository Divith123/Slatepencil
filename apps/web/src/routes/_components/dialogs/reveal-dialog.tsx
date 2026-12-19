import { Button, Callout, CommandBlock, Dialog } from "@repo/ui";

import { CopyButton } from "./copy-button";

/**
 * Shows something the one time it can be read: a key, a signing secret, a visitor's pass. It is not kept anywhere that can
 * show it again, so the dialog says so and asks for it to be saved before it is closed.
 */
export function RevealDialog({
  open,
  title,
  what,
  value,
  note,
  onClose,
}: {
  open: boolean;
  title: string;
  /** What it is, lower case: "key", "signing secret". */
  what: string;
  value: string;
  /** What to do with it, in a sentence. */
  note: string;
  onClose: () => void;
}) {
  return (
    <Dialog.Root open={open} onOpenChange={(next) => !next && onClose()}>
      <Dialog.Popup size="md">
        <Dialog.Header>
          <Dialog.Title>{title}</Dialog.Title>
          <Dialog.Description>{note}</Dialog.Description>
        </Dialog.Header>
        <Dialog.Body>
          <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_3"}>
            <Callout
              variant="warning"
              width="full"
              title={`This is the only time you can see this ${what}`}
              description="Copy it now and keep it somewhere safe. If you lose it, replace it with a new one."
            />
            <CommandBlock
              commands={[value]}
              button={<CopyButton text={value} label={`Copy the ${what}`} />}
            />
          </div>
        </Dialog.Body>
        <Dialog.Footer>
          <Button variant="solid" color="accent" onClick={onClose}>
            I have saved it
          </Button>
        </Dialog.Footer>
      </Dialog.Popup>
    </Dialog.Root>
  );
}
