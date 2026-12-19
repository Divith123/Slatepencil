import type { DeliveryDto } from "@/lib/domain/integrations";
import { Button, Dialog, Text } from "@repo/ui";

import { usePhrase } from "@/lib/institution/terms-context";
import { formatDay, relativeTime } from "@/lib/time/dates";
import { useBusy } from "@/lib/ui/busy";
import { useFailureToast } from "@/lib/ui/failure-toast";
import { resendDelivery } from "../../_lib/integrations-api";
import { eventText } from "../../_lib/labels";
import { DeliveryStatusTag } from "../status-tags";

const clock = (iso: string): string =>
  `${formatDay(iso.slice(0, 10))}, ${new Date(iso).toLocaleTimeString([], { hour: "2-digit", minute: "2-digit", second: "2-digit" })}`;

const outcome = (one: DeliveryDto["log"][number]): string => {
  if (one.error === "") return "accepted";
  return one.status === null ? "no answer" : `answered ${one.status}`;
};

/**
 * One delivery and each attempt at it: when, what the receiver answered, how long it took. It can
 * be sent again once it has finished; the copy carries the same event id, so a receiver that
 * already handled the event can tell.
 */
export function DeliveryDialog({
  hookId,
  delivery,
  canResend,
  onClose,
  onResent,
}: {
  hookId: string;
  delivery: DeliveryDto | null;
  canResend: boolean;
  onClose: () => void;
  onResent: (copy: DeliveryDto) => void;
}) {
  const say = usePhrase();
  const fail = useFailureToast();
  const [busy, runBusy] = useBusy();

  const resend = () =>
    runBusy(async () => {
      if (!delivery) return;
      try {
        onResent(await resendDelivery(hookId, delivery.id));
        onClose();
      } catch (failure) {
        fail(failure);
      }
    });

  return (
    <Dialog.Root open={delivery !== null} onOpenChange={(next) => !next && !busy && onClose()}>
      <Dialog.Popup size="md">
        <Dialog.Header>
          <Dialog.Title>{delivery ? say(eventText(delivery.type)) : ""}</Dialog.Title>
          <Dialog.Description>{delivery ? `Event ${delivery.eventId}` : ""}</Dialog.Description>
        </Dialog.Header>
        <Dialog.Body>
          {delivery ? (
            <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_3"}>
              <div className={"slatepencil-d_flex slatepencil-ai_center slatepencil-gap_2"}>
                <DeliveryStatusTag status={delivery.status} />
                <Text color="secondary">
                  {delivery.attempts === 1 ? "1 attempt" : `${delivery.attempts} attempts`}
                  {delivery.nextAttemptAt ? `, next ${relativeTime(delivery.nextAttemptAt)}` : ""}
                </Text>
              </div>
              {delivery.error ? <Text color="danger">{delivery.error}</Text> : null}
              {delivery.log.length === 0 ? (
                <Text color="secondary">Not tried yet.</Text>
              ) : (
                <ol
                  className={
                    "slatepencil-m_0 slatepencil-p_0 slatepencil-li-s_none slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_2"
                  }
                >
                  {delivery.log.map((one, index) => (
                    <li key={one.at} className={"slatepencil-d_flex slatepencil-flex-d_column"}>
                      <Text weight="medium">
                        Attempt {index + 1}: {outcome(one)}
                      </Text>
                      <Text color="tertiary">
                        {clock(one.at)} · {one.ms} ms{one.error ? ` · ${one.error}` : ""}
                      </Text>
                    </li>
                  ))}
                </ol>
              )}
            </div>
          ) : null}
        </Dialog.Body>
        <Dialog.Footer>
          <Dialog.Close>Close</Dialog.Close>
          {delivery && delivery.status !== "pending" && canResend ? (
            <Button loading={busy} onClick={() => void resend()}>
              Send again
            </Button>
          ) : null}
        </Dialog.Footer>
      </Dialog.Popup>
    </Dialog.Root>
  );
}
