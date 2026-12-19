import { useEffect, useState } from "react";

import type { PortalConversationDetailDto } from "@/lib/domain/messages";
import { Button, PageContent, Section, Text } from "@repo/ui";

import { MessageComposer } from "@/routes/_components/messages/message-composer";
import { MessageThread } from "@/routes/_components/messages/message-thread";
import { useBusy } from "@/lib/ui/busy";
import { useFailureToast } from "@/lib/ui/failure-toast";
import {
  acknowledgeMessage,
  markConversationRead,
  replyOnConversation,
} from "../../_lib/messages-api";

/**
 * One conversation with the school, from the parent's side. A message that asks to be confirmed has
 * its own button, and confirming it is recorded for the school.
 */
export function ConversationView({ initial }: { initial: PortalConversationDetailDto }) {
  const fail = useFailureToast();
  const [busy, runBusy] = useBusy();
  const [conversation, setConversation] = useState(initial);
  const [body, setBody] = useState("");

  // Opening it is what makes it read, and tells the school so.
  useEffect(() => {
    markConversationRead(initial.id).catch(() => undefined);
  }, [initial.id]);

  const run = (action: () => Promise<PortalConversationDetailDto>, done?: () => void) =>
    runBusy(async () => {
      try {
        setConversation(await action());
        done?.();
      } catch (failure) {
        fail(failure);
      }
    });

  return (
    <PageContent>
      <Section.Root>
        <Section.Header
          title={conversation.subject}
          description={`About ${conversation.personName}.${conversation.status === "closed" ? " This conversation is closed." : ""}`}
        />
        <div
          className={
            "slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_4 slatepencil-max-w_720px"
          }
        >
          <MessageThread
            messages={conversation.messages}
            viewer="family"
            renderExtra={(message) =>
              message.needsAcknowledgement &&
              message.side === "staff" &&
              !message.acknowledgedAt ? (
                <div>
                  <Button
                    variant="outline"
                    disabled={busy}
                    onClick={() => void run(() => acknowledgeMessage(conversation.id, message.id))}
                  >
                    I have read this
                  </Button>
                </div>
              ) : null
            }
          />
          {conversation.canReply ? (
            <MessageComposer
              label="Write a reply"
              value={body}
              busy={busy}
              onChange={setBody}
              onSend={() =>
                void run(
                  () => replyOnConversation(conversation.id, body.trim()),
                  () => setBody(""),
                )
              }
            />
          ) : (
            <Text color="secondary">
              This conversation is closed. You can start a new one from Messages.
            </Text>
          )}
          <div>
            <Button href="/portal/messages" variant="ghost">
              Back to messages
            </Button>
          </div>
        </div>
      </Section.Root>
    </PageContent>
  );
}
