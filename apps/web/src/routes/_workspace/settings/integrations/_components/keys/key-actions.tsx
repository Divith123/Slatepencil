import { useState } from "react";

import { INTEGRATION_LIMITS, type ClientDto, type IssuedKeyDto } from "@/lib/domain/integrations";
import { Button, DatePicker, Field, Text } from "@repo/ui";

import { ConfirmDialog } from "@/routes/_components/dialogs/confirm-dialog";
import { useDateOrder, useDatePlaceholder } from "@/lib/time/date-format-context";
import { useBusy } from "@/lib/ui/busy";
import { useFailureToast } from "@/lib/ui/failure-toast";
import { revokeKey, rotateKey } from "../../_lib/integrations-api";

/**
 * Replace and revoke, the two things done to a key that is already out. Replacing hands out a new
 * key and lets the old one work for a day so the system using it can be switched over; revoking
 * ends it at once and cannot be undone.
 */
export function KeyActions({
  client,
  onReplaced,
  onRevoked,
}: {
  client: ClientDto;
  onReplaced: (issued: IssuedKeyDto) => void;
  onRevoked: (client: ClientDto) => void;
}) {
  const fail = useFailureToast();
  const dateOrder = useDateOrder();
  const datePlaceholder = useDatePlaceholder();
  const [busy, runBusy] = useBusy();
  const [step, setStep] = useState<"replace" | "revoke" | null>(null);
  const [newEnd, setNewEnd] = useState<string | null>(null);
  const ended = client.status === "expired";

  if (client.status === "revoked") return null;

  const run = (work: () => Promise<void>) =>
    runBusy(async () => {
      try {
        await work();
        setStep(null);
      } catch (failure) {
        fail(failure);
      }
    });

  return (
    <>
      <div className={"slatepencil-d_flex slatepencil-gap_2"}>
        <Button onClick={() => setStep("replace")}>Replace key</Button>
        <Button color="danger" onClick={() => setStep("revoke")}>
          Revoke
        </Button>
      </div>
      <ConfirmDialog
        open={step === "replace"}
        title={`Replace the key for ${client.name}?`}
        confirmLabel="Replace key"
        busy={busy}
        confirmDisabled={ended && newEnd === null}
        onCancel={() => setStep(null)}
        onConfirm={() =>
          void run(async () => onReplaced(await rotateKey(client.id, ended ? newEnd : undefined)))
        }
        body={
          <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_3"}>
            <Text>
              You get a new key to give to the system. The old one keeps working for{" "}
              {INTEGRATION_LIMITS.rotationGraceHours} hours, so nothing stops while you switch.
            </Text>
            {ended ? (
              <Field.Root>
                <Field.Label htmlFor="replace-ends">
                  This key has ended. Choose a new last day
                </Field.Label>
                <DatePicker
                  id="replace-ends"
                  dateFormat={dateOrder}
                  weekStartsOn={1}
                  placeholder={datePlaceholder}
                  value={newEnd}
                  onChange={setNewEnd}
                />
              </Field.Root>
            ) : null}
          </div>
        }
      />
      <ConfirmDialog
        open={step === "revoke"}
        tone="danger"
        title={`Revoke the key for ${client.name}?`}
        confirmLabel="Revoke"
        busy={busy}
        onCancel={() => setStep(null)}
        onConfirm={() => void run(async () => onRevoked(await revokeKey(client.id)))}
        body="It stops working the moment you confirm, including a key it replaced. The system using it will be refused until it is given a new one. This cannot be undone."
      />
    </>
  );
}
