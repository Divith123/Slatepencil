import { useState } from "react";
import { REQUEST_TYPES, isOpen, type RequestDetailDto } from "@/lib/domain/requests";
import { Button, DetailSection, Field, Input, Text, Textarea } from "@repo/ui";

import { ConfirmDialog } from "@/routes/_components/dialogs/confirm-dialog";
import { usePhrase } from "@/lib/institution/terms-context";
import { useBusy } from "@/lib/ui/busy";
import { useFailureToast } from "@/lib/ui/failure-toast";
import {
  decideRequest,
  escalateRequest,
  reopenRequest,
  withdrawRequest,
} from "../../_lib/requests-api";

type Asking = "escalate" | "withdraw" | null;

/**
 * What can be done with a request now. The person deciding ends it the way its type ends: a leave
 * or fee query is approved or declined, anything else is resolved. Escalating and withdrawing ask
 * first, since neither can be taken back from here.
 */
export function RequestDecision({
  request,
  onChanged,
}: {
  request: RequestDetailDto;
  onChanged: (request: RequestDetailDto) => void;
}) {
  const say = usePhrase();
  const fail = useFailureToast();
  const [note, setNote] = useState("");
  const [reason, setReason] = useState("");
  const [asking, setAsking] = useState<Asking>(null);
  const [busy, runBusy] = useBusy();
  const open = isOpen(request.status);
  const decides = REQUEST_TYPES[request.type].outcome === "decide";
  const { can } = request;

  async function run(action: () => Promise<RequestDetailDto>) {
    await runBusy(async () => {
      try {
        onChanged(await action());
        setNote("");
        setAsking(null);
      } catch (failure) {
        fail(failure);
      }
    });
  }

  if (!can.handle && !can.escalate && !can.withdraw) return null;
  if (!open && !(can.handle && request.status !== "withdrawn")) return null;

  return (
    <DetailSection title={open ? "Decide" : "Closed"}>
      <div
        className={
          "slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_2 slatepencil-px_3"
        }
      >
        {open && can.handle ? (
          <>
            <Field.Root>
              <Field.Label htmlFor="request-note">
                {decides ? "Note for the person who asked" : "What was done"}
              </Field.Label>
              <Textarea
                id="request-note"
                value={note}
                onValueChange={setNote}
                resize="auto"
                maxRows={6}
                maxLength={1000}
              />
              {decides ? (
                <Field.Description>
                  A decline needs a reason. They read it as written.
                </Field.Description>
              ) : null}
            </Field.Root>
            <div className={"slatepencil-d_flex slatepencil-flex-wrap_wrap slatepencil-gap_2"}>
              {decides ? (
                <>
                  <Button
                    variant="solid"
                    color="accent"
                    loading={busy}
                    onClick={() => void run(() => decideRequest(request.id, "approved", note))}
                  >
                    Approve
                  </Button>
                  <Button
                    variant="outline"
                    disabled={busy || note.trim() === ""}
                    onClick={() => void run(() => decideRequest(request.id, "declined", note))}
                  >
                    Decline
                  </Button>
                </>
              ) : (
                <Button
                  variant="solid"
                  color="accent"
                  loading={busy}
                  onClick={() => void run(() => decideRequest(request.id, "resolved", note))}
                >
                  Mark resolved
                </Button>
              )}
            </div>
            {request.type === "leave" ? (
              <Text color="tertiary">
                {say(
                  "Approving marks the {person} on leave for the working days it covers. A day already marked on the register keeps its mark.",
                )}
              </Text>
            ) : null}
          </>
        ) : null}
        {!open ? (
          <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_2"}>
            {request.decisionNote ? <Text color="secondary">{request.decisionNote}</Text> : null}
            <div>
              <Button
                variant="outline"
                loading={busy}
                onClick={() => void run(() => reopenRequest(request.id))}
              >
                Open again
              </Button>
            </div>
          </div>
        ) : null}
        {open && (can.escalate || can.withdraw) ? (
          <div className={"slatepencil-d_flex slatepencil-flex-wrap_wrap slatepencil-gap_2"}>
            {can.escalate && !request.escalated ? (
              <Button variant="ghost" onClick={() => setAsking("escalate")}>
                Escalate
              </Button>
            ) : null}
            {can.withdraw ? (
              <Button variant="ghost" onClick={() => setAsking("withdraw")}>
                Withdraw
              </Button>
            ) : null}
          </div>
        ) : null}
      </div>
      <ConfirmDialog
        open={asking !== null}
        title={asking === "escalate" ? "Escalate this request?" : "Withdraw this request?"}
        body={
          asking === "escalate" ? (
            <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_3"}>
              <Text color="secondary">
                It goes to the administrators&apos; inbox as well, marked escalated. It can be
                escalated once.
              </Text>
              <Input
                aria-label="Why it is being escalated"
                placeholder="Why, in a line"
                value={reason}
                onValueChange={setReason}
                maxLength={500}
                autoComplete="off"
              />
            </div>
          ) : (
            "It closes as withdrawn and nobody needs to act on it any more."
          )
        }
        confirmLabel={asking === "escalate" ? "Escalate" : "Withdraw"}
        busy={busy}
        onCancel={() => setAsking(null)}
        onConfirm={() =>
          void run(() =>
            asking === "escalate"
              ? escalateRequest(request.id, reason)
              : withdrawRequest(request.id),
          )
        }
      />
    </DetailSection>
  );
}
