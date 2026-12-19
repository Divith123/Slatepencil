import { useMemo } from "react";

import type { ConversationDto } from "@/lib/domain/messages";
import {
  IconClock,
  IconMessage,
  IconMortarboard,
  IconTarget,
  IconUser,
  OverflowingTextWithTooltip,
  Tag,
} from "@repo/ui";

import type { GridColumn } from "@/routes/_components/data-grid/grid-types";
import { useTerms } from "@/lib/institution/terms-context";
import { relativeTime } from "@/lib/time/dates";
import { CONVERSATION_STATUS } from "../_lib/format";

export function useConversationColumns(): GridColumn<ConversationDto>[] {
  const terms = useTerms();
  return useMemo(
    () => [
      {
        id: "subject",
        label: "Topic",
        icon: <IconMessage />,
        width: 300,
        primary: true,
        render: (row) => (
          <span
            className={
              "slatepencil-d_flex slatepencil-ai_center slatepencil-gap_1.5 slatepencil-min-w_0px"
            }
          >
            <OverflowingTextWithTooltip text={row.subject} />
            {row.unread ? (
              <Tag color="sky" weight="medium">
                New
              </Tag>
            ) : null}
            {row.urgent ? (
              <Tag color="red" weight="medium">
                Urgent
              </Tag>
            ) : null}
          </span>
        ),
      },
      {
        id: "person",
        label: terms.person.one,
        icon: <IconMortarboard />,
        width: 200,
        tone: "secondary",
        render: (row) => <OverflowingTextWithTooltip text={row.person.name} />,
      },
      {
        id: "last",
        label: "Latest",
        icon: <IconMessage />,
        width: 320,
        tone: "secondary",
        render: (row) => (
          <OverflowingTextWithTooltip
            text={`${row.lastSide === "family" ? "Family: " : "You: "}${row.lastPreview}`}
          />
        ),
      },
      {
        id: "held",
        label: "Held by",
        icon: <IconUser />,
        width: 200,
        tone: "secondary",
        render: (row) =>
          row.participants.length === 0
            ? "Waiting for someone"
            : row.participants.map((one) => one.name).join(", "),
      },
      {
        id: "status",
        label: "State",
        icon: <IconTarget />,
        width: 120,
        render: (row) => (
          <Tag color={CONVERSATION_STATUS[row.status].color} weight="medium">
            {CONVERSATION_STATUS[row.status].label}
          </Tag>
        ),
      },
      {
        id: "when",
        label: "Latest message",
        icon: <IconClock />,
        width: 150,
        tone: "secondary",
        render: (row) => relativeTime(row.lastMessageAt),
      },
    ],
    [terms],
  );
}
