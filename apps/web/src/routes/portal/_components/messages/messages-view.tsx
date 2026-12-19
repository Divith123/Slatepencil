import { useRouter } from "@/lib/nav";
import { useState } from "react";

import { MESSAGE_LIMITS, messageProblems, type PortalConversationDto } from "@/lib/domain/messages";
import {
  Button,
  Card,
  Field,
  Heading,
  IconPlus,
  Input,
  PageContent,
  Section,
  Tag,
  Text,
  Textarea,
} from "@repo/ui";

import { OptionSelect } from "@/routes/_components/forms/fields/option-select";
import { lower } from "@/lib/institution/terms";
import { usePhrase, useTerms } from "@/lib/institution/terms-context";
import { relativeTime } from "@/lib/time/dates";
import { useBusy } from "@/lib/ui/busy";
import { startConversation } from "../../_lib/messages-api";
import { PortalEmpty } from "../shell/portal-empty";
import { usePortal } from "../shell/portal-context";

function NewMessage({ onCancel }: { onCancel: () => void }) {
  const router = useRouter();
  const { children } = usePortal();
  const terms = useTerms();
  const place = lower(terms.institution.one);
  const [childId, setChildId] = useState<string | null>(children[0]?.id ?? null);
  const [subject, setSubject] = useState("");
  const [body, setBody] = useState("");
  const [error, setError] = useState<string | null>(null);
  const [busy, runBusy] = useBusy();
  const problems = messageProblems({ subject, body });

  async function send() {
    if (childId === null || problems.length > 0) return;
    await runBusy(async () => {
      setError(null);
      try {
        const started = await startConversation({
          childId,
          subject: subject.trim(),
          body: body.trim(),
        });
        router.push(`/portal/messages/${started.id}`);
      } catch (failure) {
        setError(failure instanceof Error ? failure.message : "Your message could not be sent.");
      }
    });
  }

  return (
    <Card.Root width="full">
      <Card.Content>
        <form
          aria-label={`Write to the ${place}`}
          noValidate
          className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_3"}
          onSubmit={(event) => {
            event.preventDefault();
            void send();
          }}
        >
          <Heading level={3} size="md">
            {`Write to the ${place}`}
          </Heading>
          {children.length > 1 ? (
            <Field.Root>
              <Field.Label htmlFor="portal-message-child">About</Field.Label>
              <OptionSelect
                id="portal-message-child"
                value={childId}
                options={children.map((one) => ({ value: one.id, label: one.name }))}
                onChange={setChildId}
              />
            </Field.Root>
          ) : null}
          <Field.Root>
            <Field.Label htmlFor="portal-message-subject">Topic</Field.Label>
            <Input
              id="portal-message-subject"
              autoComplete="off"
              maxLength={MESSAGE_LIMITS.subject}
              value={subject}
              onValueChange={setSubject}
            />
          </Field.Root>
          <Field.Root>
            <Field.Label htmlFor="portal-message-body">Message</Field.Label>
            <Textarea
              id="portal-message-body"
              resize="auto"
              maxRows={10}
              maxLength={MESSAGE_LIMITS.body}
              value={body}
              onValueChange={setBody}
            />
          </Field.Root>
          {error ? (
            <Text color="danger" role="alert">
              {error}
            </Text>
          ) : null}
          <div className={"slatepencil-d_flex slatepencil-gap_2"}>
            <Button
              type="submit"
              variant="solid"
              color="accent"
              loading={busy}
              disabled={problems.length > 0}
            >
              Send
            </Button>
            <Button variant="ghost" onClick={onCancel}>
              Cancel
            </Button>
          </div>
        </form>
      </Card.Content>
    </Card.Root>
  );
}

function ConversationCard({ conversation }: { conversation: PortalConversationDto }) {
  return (
    <Card.Root width="full">
      <Card.Content>
        <article
          aria-label={conversation.subject}
          className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_2"}
        >
          <div
            className={
              "slatepencil-d_flex slatepencil-flex-wrap_wrap slatepencil-ai_center slatepencil-gap_2"
            }
          >
            <Heading level={3} size="md">
              {conversation.subject}
            </Heading>
            {conversation.unread ? (
              <Tag color="sky" weight="medium">
                New
              </Tag>
            ) : null}
            {conversation.urgent ? (
              <Tag color="red" weight="medium">
                Urgent
              </Tag>
            ) : null}
            {conversation.toAcknowledge > 0 ? (
              <Tag color="amber" weight="medium">
                To confirm
              </Tag>
            ) : null}
            {conversation.status === "closed" ? (
              <Tag color="gray" weight="medium">
                Closed
              </Tag>
            ) : null}
          </div>
          <Text color="tertiary">
            {`${conversation.personName} · ${relativeTime(conversation.lastMessageAt)}`}
          </Text>
          <Text color="secondary">
            {`${conversation.lastSide === "family" ? "You: " : ""}${conversation.lastPreview}`}
          </Text>
          <div>
            <Button
              href={`/portal/messages/${conversation.id}`}
              variant={conversation.unread ? "solid" : "outline"}
              color={conversation.unread ? "accent" : undefined}
            >
              Open
            </Button>
          </div>
        </article>
      </Card.Content>
    </Card.Root>
  );
}

/** What the school and a parent have written to each other, the newest first, and a way to write. */
export function MessagesView({ initial }: { initial: PortalConversationDto[] }) {
  const say = usePhrase();
  const terms = useTerms();
  const [writing, setWriting] = useState(false);
  const place = lower(terms.institution.one);
  const unread = initial.filter((one) => one.unread).length;

  return (
    <PageContent>
      <Section.Root>
        <Section.Header
          title="Messages"
          description={
            initial.length === 0
              ? undefined
              : unread === 0
                ? "Nothing new."
                : `${unread} with something new.`
          }
          adornment={
            writing ? undefined : (
              <Button
                variant="solid"
                color="accent"
                startIcon={<IconPlus size="var(--t-icon-size-md)" />}
                onClick={() => setWriting(true)}
              >
                {`Write to the ${place}`}
              </Button>
            )
          }
        />
        <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_3"}>
          {writing ? <NewMessage onCancel={() => setWriting(false)} /> : null}
          {initial.length === 0 && !writing ? (
            <PortalEmpty
              mascot="otter"
              title="No messages yet"
              description={say(
                "When the {institution} writes to you about your child, or you write to them, it stays here.",
              )}
              actions={[{ label: `Write to the ${place}`, onClick: () => setWriting(true) }]}
            />
          ) : (
            initial.map((one) => <ConversationCard key={one.id} conversation={one} />)
          )}
        </div>
      </Section.Root>
    </PageContent>
  );
}
