import { useState } from "react";

import { Button, Tag, Text } from "@repo/ui";

import { usePhrase } from "@/lib/institution/terms-context";
import { useBusy } from "@/lib/ui/busy";
import { useFailureToast } from "@/lib/ui/failure-toast";
import { confirmNotice } from "../../_lib/notices-api";
import type { PortalNotice } from "../../_lib/types";

/** The line at the foot of a notice that asks to be confirmed: the button, or the fact that it was. */
export function NoticeConfirm({ notice }: { notice: PortalNotice }) {
  const say = usePhrase();
  const fail = useFailureToast();
  const [busy, runBusy] = useBusy();
  const [done, setDone] = useState(notice.acknowledged);
  if (!notice.requireAcknowledgement) return null;

  if (done) {
    return (
      <div>
        <Tag color="green" weight="medium">
          You confirmed this
        </Tag>
      </div>
    );
  }
  return (
    <div
      className={
        "slatepencil-d_flex slatepencil-flex-d_column slatepencil-ai_flex-start slatepencil-gap_2"
      }
    >
      <Text color="secondary">
        {notice.acknowledgedEarlier
          ? "The words changed since you confirmed it. Please read it again."
          : say("The {institution} asks you to confirm you have read this.")}
      </Text>
      <Button
        variant="solid"
        color="accent"
        loading={busy}
        onClick={() =>
          void runBusy(async () => {
            try {
              await confirmNotice(notice.id);
              setDone(true);
            } catch (failure) {
              fail(failure);
            }
          })
        }
      >
        I have read this
      </Button>
    </div>
  );
}
