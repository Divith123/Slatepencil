import { useEffect, useState } from "react";

import { WORKFLOW_LIMITS, type FlowDto } from "@/lib/domain/workflows";
import { Button, Dialog, Field, Input, Text } from "@repo/ui";

import { useBusy } from "@/lib/ui/busy";
import { createFlow } from "../_lib/workflows-api";

/** Names a new flow. Its steps are written on its own page, and it stays paused until it is switched on. */
export function NewFlowDialog({
  open,
  onClose,
  onCreated,
}: {
  open: boolean;
  onClose: () => void;
  onCreated: (flow: FlowDto) => void;
}) {
  const [name, setName] = useState("");
  const [error, setError] = useState<string | null>(null);
  const [busy, runBusy] = useBusy();

  useEffect(() => {
    if (open) {
      setName("");
      setError(null);
    }
  }, [open]);

  // A flow needs a step to be saved, so it starts with one to be named and given approvers.
  const create = () =>
    runBusy(async () => {
      setError(null);
      try {
        onCreated(
          await createFlow({
            name: name.trim(),
            steps: [{ name: "Approval", roles: ["admin"], memberIds: [], appliesFromAmount: 0 }],
          }),
        );
      } catch (failure) {
        setError(failure instanceof Error ? failure.message : "The flow could not be made.");
      }
    });

  return (
    <Dialog.Root open={open} onOpenChange={(next) => !next && !busy && onClose()}>
      <Dialog.Popup size="sm">
        <Dialog.Header>
          <Dialog.Title>New flow</Dialog.Title>
          <Dialog.Description>
            Name the process, such as “Trip approval”. You choose who approves it next.
          </Dialog.Description>
        </Dialog.Header>
        <Dialog.Body>
          <Field.Root>
            <Field.Label htmlFor="new-flow-name">Name</Field.Label>
            <Input
              id="new-flow-name"
              autoComplete="off"
              maxLength={WORKFLOW_LIMITS.name}
              value={name}
              onValueChange={setName}
            />
          </Field.Root>
          {error ? (
            <Text color="danger" role="alert">
              {error}
            </Text>
          ) : null}
        </Dialog.Body>
        <Dialog.Footer>
          <Dialog.Close>Cancel</Dialog.Close>
          <Button
            variant="solid"
            color="accent"
            loading={busy}
            disabled={name.trim() === ""}
            onClick={() => void create()}
          >
            Make flow
          </Button>
        </Dialog.Footer>
      </Dialog.Popup>
    </Dialog.Root>
  );
}
