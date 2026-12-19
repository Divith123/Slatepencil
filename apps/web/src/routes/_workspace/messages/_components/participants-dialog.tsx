import { useEffect, useState } from "react";

import { Button, Checkbox, Dialog, Text } from "@repo/ui";
import type { Member } from "@/lib/directory/members";

/** Chooses which members of staff hold a conversation. */
export function ParticipantsDialog({
  open,
  busy,
  members,
  held,
  onSave,
  onClose,
}: {
  open: boolean;
  busy: boolean;
  members: readonly Member[];
  /** The member ids that hold it now. */
  held: readonly string[];
  onSave: (memberIds: string[]) => void;
  onClose: () => void;
}) {
  const [picked, setPicked] = useState<string[]>([...held]);

  // Each opening starts from who holds it now, so a half-made choice is never kept.
  useEffect(() => {
    if (open) setPicked([...held]);
  }, [open, held]);

  const toggle = (id: string) =>
    setPicked((current) =>
      current.includes(id) ? current.filter((one) => one !== id) : [...current, id],
    );

  return (
    <Dialog.Root open={open} onOpenChange={(next) => !next && !busy && onClose()}>
      <Dialog.Popup size="sm">
        <Dialog.Header>
          <Dialog.Title>Who holds this conversation</Dialog.Title>
          <Dialog.Description>
            They can read and answer it. Anyone who may read every conversation sees it anyway.
          </Dialog.Description>
        </Dialog.Header>
        <Dialog.Body>
          <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_1"}>
            {members.length === 0 ? (
              <Text color="secondary">There is nobody to choose.</Text>
            ) : null}
            {members.map((member) => (
              <Checkbox
                variant="soft"
                key={member.id}
                checked={picked.includes(member.id)}
                onCheckedChange={() => toggle(member.id)}
              >
                {member.name}
              </Checkbox>
            ))}
          </div>
        </Dialog.Body>
        <Dialog.Footer>
          <Dialog.Close>Cancel</Dialog.Close>
          <Button variant="solid" color="accent" loading={busy} onClick={() => onSave(picked)}>
            Save
          </Button>
        </Dialog.Footer>
      </Dialog.Popup>
    </Dialog.Root>
  );
}
