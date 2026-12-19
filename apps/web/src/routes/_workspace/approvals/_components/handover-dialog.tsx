import { useEffect, useState } from "react";

import { WORKFLOW_LIMITS } from "@/lib/domain/workflows";
import { Button, Dialog, Field, Textarea } from "@repo/ui";

import { OptionSelect } from "@/routes/_components/forms/fields/option-select";
import type { Member } from "@/lib/directory/members";

/** Chooses one more person to approve the step a request is at, for when its approvers are away. */
export function HandoverDialog({
  open,
  busy,
  members,
  onSubmit,
  onClose,
}: {
  open: boolean;
  busy: boolean;
  members: readonly Member[];
  onSubmit: (input: { memberId: string; note: string }) => void;
  onClose: () => void;
}) {
  const [memberId, setMemberId] = useState<string | null>(null);
  const [note, setNote] = useState("");

  useEffect(() => {
    if (open) {
      setMemberId(null);
      setNote("");
    }
  }, [open]);

  return (
    <Dialog.Root open={open} onOpenChange={(next) => !next && !busy && onClose()}>
      <Dialog.Popup size="sm">
        <Dialog.Header>
          <Dialog.Title>Hand this step to someone</Dialog.Title>
          <Dialog.Description>
            They can approve this step as well as those already named. Whoever asked, and anyone who
            approved an earlier step, cannot be chosen.
          </Dialog.Description>
        </Dialog.Header>
        <Dialog.Body>
          <Field.Root>
            <Field.Label htmlFor="handover-person">Who</Field.Label>
            <OptionSelect
              id="handover-person"
              value={memberId}
              placeholder="Choose a person"
              options={members.map((one) => ({
                value: one.id,
                label: `${one.name}, ${one.roleLabel}`,
              }))}
              onChange={setMemberId}
            />
          </Field.Root>
          <Field.Root>
            <Field.Label htmlFor="handover-note">Note (optional)</Field.Label>
            <Textarea
              id="handover-note"
              resize="auto"
              maxRows={4}
              maxLength={WORKFLOW_LIMITS.note}
              value={note}
              onValueChange={setNote}
            />
          </Field.Root>
        </Dialog.Body>
        <Dialog.Footer>
          <Dialog.Close>Cancel</Dialog.Close>
          <Button
            variant="solid"
            color="accent"
            loading={busy}
            disabled={memberId === null}
            onClick={() => memberId && onSubmit({ memberId, note: note.trim() })}
          >
            Hand over
          </Button>
        </Dialog.Footer>
      </Dialog.Popup>
    </Dialog.Root>
  );
}
