import type { ReactNode } from "react";

import type { MessageDto, MessageSide } from "@/lib/domain/messages";
import { Tag, Text } from "@repo/ui";

import { relativeTime } from "@/lib/time/dates";

/**
 * A conversation's messages, oldest first. The viewer's own are set apart from the other side's, so
 * who said what is clear at a glance. `extra` adds to a message, such as a button to confirm it.
 */
export function MessageThread({
  messages,
  viewer,
  renderExtra,
}: {
  messages: readonly MessageDto[];
  viewer: MessageSide;
  renderExtra?: (message: MessageDto) => ReactNode;
}) {
  return (
    <ol
      aria-label="Messages"
      className={
        "slatepencil-li-s_none slatepencil-m_0 slatepencil-p_0 slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_3"
      }
    >
      {messages.map((message) => {
        const mine = message.side === viewer;
        return (
          <li
            key={message.id}
            className={
              mine
                ? "slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_1.5 slatepencil-p_3 slatepencil-bdr_md slatepencil-border-style_solid slatepencil-bd-w_default slatepencil-bd-c_border.color.light"
                : "slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_1.5 slatepencil-p_3 slatepencil-bdr_md slatepencil-border-style_solid slatepencil-bd-w_default slatepencil-bd-c_border.color.light slatepencil-bg-c_background.transparent.lighter"
            }
          >
            <div
              className={
                "slatepencil-d_flex slatepencil-flex-wrap_wrap slatepencil-ai_center slatepencil-gap_2"
              }
            >
              <Text weight="medium">{mine ? "You" : message.authorName}</Text>
              <Text color="tertiary" title={new Date(message.createdAt).toLocaleString()}>
                {relativeTime(message.createdAt)}
              </Text>
              {message.urgent ? (
                <Tag color="red" weight="medium">
                  Urgent
                </Tag>
              ) : null}
              {message.needsAcknowledgement ? (
                <Tag color={message.acknowledgedAt ? "green" : "amber"} weight="medium">
                  {message.acknowledgedAt ? "Confirmed" : "Asks for confirmation"}
                </Tag>
              ) : null}
            </div>
            <Text className={"slatepencil-white-space_pre-wrap slatepencil-ov-wrap_break-word"}>
              {message.body}
            </Text>
            {renderExtra?.(message)}
          </li>
        );
      })}
    </ol>
  );
}
