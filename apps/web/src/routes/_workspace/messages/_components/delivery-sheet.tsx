import { STAGE_LABEL, type DeliveryDto, type MessageDto } from "@/lib/domain/messages";
import { Table, Tag, Text } from "@repo/ui";

import { plural } from "@/lib/format/plural";
import { usePhrase } from "@/lib/institution/terms-context";
import { relativeTime } from "@/lib/time/dates";
import { STAGE_COLOR } from "../_lib/format";

const COLUMNS = "minmax(0, 1.2fr) 90px minmax(0, 1.6fr) 150px";
const CHANNEL = { app: "Portal", email: "Email" } as const;

/** The moment a delivery last moved on. */
const latest = (one: DeliveryDto): string | null =>
  one.acknowledgedAt ??
  one.readAt ??
  one.deliveredAt ??
  one.acceptedAt ??
  one.failedAt ??
  one.sentAt;

/**
 * How far each message got for each person it was sent to. A stage is only shown when it is known:
 * the mail provider taking an email is not the email arriving, and opening the portal says nothing
 * about the email.
 */
export function DeliverySheet({ messages }: { messages: readonly MessageDto[] }) {
  const say = usePhrase();
  return (
    <div
      className={
        "slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_5 slatepencil-ov-y_auto slatepencil-p_6 mdDown:slatepencil-p_4"
      }
    >
      {messages.map((message) => (
        <section
          key={message.id}
          aria-label={`Delivery of the message from ${message.authorName}`}
          className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_2"}
        >
          <div
            className={
              "slatepencil-d_flex slatepencil-flex-wrap_wrap slatepencil-ai_center slatepencil-gap_2"
            }
          >
            <Text weight="medium">{message.authorName}</Text>
            <Text color="tertiary">{relativeTime(message.createdAt)}</Text>
            {message.urgent ? (
              <Tag color="red" weight="medium">
                Urgent
              </Tag>
            ) : null}
          </div>
          <Text color="secondary" className={"slatepencil-white-space_pre-wrap"}>
            {message.body.length > 160 ? `${message.body.slice(0, 159)}…` : message.body}
          </Text>
          {message.unreachable > 0 ? (
            <Text color="secondary">
              {say(
                `${plural(message.unreachable, "{guardian} has", "{guardian.many} have")} no account in the portal, so could not be given this.`,
              )}
            </Text>
          ) : null}
          {message.deliveries.length === 0 ? (
            <Text color="tertiary">It was not sent to anyone.</Text>
          ) : (
            <Table.Root>
              <Table.Row columns={COLUMNS}>
                <Table.Header>Sent to</Table.Header>
                <Table.Header>By</Table.Header>
                <Table.Header>How far it got</Table.Header>
                <Table.Header>When</Table.Header>
              </Table.Row>
              <Table.Body>
                {message.deliveries.map((delivery) => (
                  <Table.Row key={delivery.id} columns={COLUMNS}>
                    <Table.Cell tone="primary">{delivery.recipientName}</Table.Cell>
                    <Table.Cell>{CHANNEL[delivery.channel]}</Table.Cell>
                    <Table.Cell>
                      <span
                        className={
                          "slatepencil-d_flex slatepencil-flex-d_column slatepencil-ai_flex-start slatepencil-gap_0.5"
                        }
                      >
                        <Tag color={STAGE_COLOR[delivery.stage]} weight="medium">
                          {STAGE_LABEL[delivery.stage]}
                        </Tag>
                        {delivery.failure ? <Text color="tertiary">{delivery.failure}</Text> : null}
                      </span>
                    </Table.Cell>
                    <Table.Cell>
                      {latest(delivery) ? relativeTime(latest(delivery) as string) : ""}
                    </Table.Cell>
                  </Table.Row>
                ))}
              </Table.Body>
            </Table.Root>
          )}
        </section>
      ))}
    </div>
  );
}
