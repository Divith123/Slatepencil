import { useEffect, useState } from "react";

import type { ConversationDetailDto } from "@/lib/domain/messages";
import {
  Button,
  Checkbox,
  IconCalendar,
  IconFile,
  IconMessage,
  IconMortarboard,
  IconUser,
  Link,
  PropertyList,
  Tag,
  Text,
} from "@repo/ui";

import { AsideTabsPage } from "@/routes/_components/layout/module/aside-tabs-page";
import { MessageComposer } from "@/routes/_components/messages/message-composer";
import { MessageThread } from "@/routes/_components/messages/message-thread";
import { AsideHeading } from "@/routes/_components/records/layout/aside-heading";
import { usePhrase, useTerms } from "@/lib/institution/terms-context";
import { usePageTitle } from "@/lib/shell/page-title";
import { relativeTime } from "@/lib/time/dates";
import { useBusy } from "@/lib/ui/busy";
import { useFailureToast } from "@/lib/ui/failure-toast";
import { CONVERSATION_STATUS } from "../_lib/format";
import {
  closeConversation,
  holdConversation,
  markConversationRead,
  reopenConversation,
  replyOnConversation,
  takeConversation,
} from "../_lib/messages-api";
import { DeliverySheet } from "./delivery-sheet";
import { ParticipantsDialog } from "./participants-dialog";
import type { Member } from "@/lib/directory/members";

/**
 * One conversation with a family: who holds it and where it stands on the left, and on the right
 * the messages with a box to answer, and the log of how each one was delivered.
 */
export function ConversationPage({
  initial,
  members,
  initialTab,
  canEdit,
}: {
  initial: ConversationDetailDto;
  members: readonly Member[];
  initialTab?: string;
  canEdit: boolean;
}) {
  const terms = useTerms();
  const say = usePhrase();
  const fail = useFailureToast();
  const [busy, runBusy] = useBusy();
  const [conversation, setConversation] = useState(initial);
  const [body, setBody] = useState("");
  const [urgent, setUrgent] = useState(false);
  const [confirm, setConfirm] = useState(false);
  const [choosing, setChoosing] = useState(false);
  usePageTitle(conversation.subject);

  // Opening it is what makes it read for this person; the list shows the change when they go back.
  useEffect(() => {
    markConversationRead(initial.id).catch(() => undefined);
  }, [initial.id]);

  const status = CONVERSATION_STATUS[conversation.status];
  const open = conversation.status === "open";

  const run = (action: () => Promise<ConversationDetailDto>, done?: () => void) =>
    runBusy(async () => {
      try {
        setConversation(await action());
        done?.();
      } catch (failure) {
        fail(failure);
      } finally {
        setChoosing(false);
      }
    });

  const send = () =>
    run(
      () =>
        replyOnConversation(conversation.id, {
          body: body.trim(),
          urgent,
          needsAcknowledgement: confirm,
        }),
      () => {
        setBody("");
        setUrgent(false);
        setConfirm(false);
      },
    );

  const aside = (
    <>
      <AsideHeading title={conversation.subject}>
        <Tag color={status.color} weight="medium">
          {status.label}
        </Tag>
        {conversation.urgent ? (
          <Tag color="red" weight="medium">
            Urgent
          </Tag>
        ) : null}
      </AsideHeading>
      <PropertyList.Root>
        <PropertyList.Property icon={<IconMortarboard />} label={terms.person.one}>
          <Link href={`/students/${conversation.person.id}`}>
            {[conversation.person.name, conversation.person.className].filter(Boolean).join(", ")}
          </Link>
        </PropertyList.Property>
        <PropertyList.Property icon={<IconUser />} label="Held by">
          {conversation.participants.length === 0
            ? "Waiting for someone"
            : conversation.participants.map((one) => one.name).join(", ")}
        </PropertyList.Property>
        <PropertyList.Property icon={<IconMessage />} label="Started by">
          {conversation.startedBy === "family"
            ? `${conversation.createdByName} (${say("{parent}")})`
            : conversation.createdByName}
        </PropertyList.Property>
        <PropertyList.Property icon={<IconCalendar />} label="Latest message">
          {relativeTime(conversation.lastMessageAt)}
        </PropertyList.Property>
        <PropertyList.Property icon={<IconFile />} label="Messages">
          {conversation.messageCount.toLocaleString("en-US")}
        </PropertyList.Property>
      </PropertyList.Root>
      <div
        className={
          "slatepencil-d_flex slatepencil-flex-d_column slatepencil-ai_flex-start slatepencil-gap_2 slatepencil-p_3"
        }
      >
        {!conversation.canManage && canEdit ? (
          <Button
            variant="solid"
            color="accent"
            disabled={busy}
            onClick={() => void run(() => takeConversation(conversation.id))}
          >
            Take this conversation
          </Button>
        ) : null}
        {conversation.canManage ? (
          <>
            <Button variant="outline" disabled={busy} onClick={() => setChoosing(true)}>
              Change who holds it
            </Button>
            <Button
              variant="ghost"
              disabled={busy}
              onClick={() =>
                void run(() =>
                  open ? closeConversation(conversation.id) : reopenConversation(conversation.id),
                )
              }
            >
              {open ? "Close conversation" : "Open it again"}
            </Button>
          </>
        ) : null}
      </div>
    </>
  );

  return (
    <>
      <AsideTabsPage
        label="Conversation"
        initialTab={initialTab}
        aside={aside}
        tabs={[
          {
            id: "messages",
            label: "Messages",
            icon: IconMessage,
            content: (
              <div
                className={
                  "slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_4 slatepencil-ov-y_auto slatepencil-p_6 mdDown:slatepencil-p_4"
                }
              >
                <MessageThread messages={conversation.messages} viewer="staff" />
                {open && canEdit ? (
                  <MessageComposer
                    label="Write a reply"
                    value={body}
                    busy={busy}
                    onChange={setBody}
                    onSend={() => void send()}
                    extras={
                      <>
                        <Checkbox variant="soft" checked={urgent} onCheckedChange={setUrgent}>
                          Urgent
                        </Checkbox>
                        <Checkbox variant="soft" checked={confirm} onCheckedChange={setConfirm}>
                          Ask them to confirm
                        </Checkbox>
                      </>
                    }
                  />
                ) : (
                  <Text color="secondary">
                    {open
                      ? "You can read this conversation but not answer it."
                      : "This conversation is closed."}
                  </Text>
                )}
              </div>
            ),
          },
          {
            id: "delivery",
            label: "Delivery",
            icon: IconFile,
            content: <DeliverySheet messages={conversation.messages} />,
          },
        ]}
      />
      <ParticipantsDialog
        open={choosing}
        busy={busy}
        members={members}
        held={conversation.participants.map((one) => one.id)}
        onSave={(ids) => void run(() => holdConversation(conversation.id, ids))}
        onClose={() => setChoosing(false)}
      />
    </>
  );
}
