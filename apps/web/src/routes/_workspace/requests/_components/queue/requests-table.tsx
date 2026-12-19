import { useMemo } from "react";
import type { RequestDto } from "@/lib/domain/requests";
import {
  IconCalendarTime,
  IconAlignLeft,
  IconTicket,
  IconSchool,
  IconTag,
  IconUser,
  IconUsers,
  Tag,
  Text,
} from "@repo/ui";

import { DataGrid } from "@/routes/_components/data-grid/data-grid";
import type { GridColumn } from "@/routes/_components/data-grid/grid-types";
import { lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";
import { formatDayShort } from "@/lib/time/dates";
import {
  CHANNEL_LABELS,
  TYPE_ICONS,
  dueLabel,
  requestLabel,
  typeLabel,
} from "../../_lib/presentation";
import { RequestStatusTag } from "../request/request-tags";

/** The requests as a table: what was asked, about whom, by when, and how it stands. */
export function RequestsTable({
  requests,
  total,
  today,
  openId,
  hasMore,
  pending,
  onOpen,
  onEndReached,
}: {
  requests: RequestDto[];
  total: number;
  today: string;
  openId: string | null;
  hasMore: boolean;
  pending?: boolean;
  onOpen: (id: string) => void;
  onEndReached: () => void;
}) {
  const terms = useTerms();
  const columns = useMemo<GridColumn<RequestDto>[]>(
    () => [
      {
        id: "number",
        label: "No.",
        icon: <IconTicket />,
        width: 96,
        tone: "secondary",
        render: (request) => <Text color="tertiary">{requestLabel(request.number)}</Text>,
      },
      {
        id: "subject",
        label: "Request",
        icon: <IconAlignLeft />,
        width: 320,
        primary: true,
        render: (request) => (
          <span
            className={
              "slatepencil-d_flex slatepencil-ai_center slatepencil-gap_1.5 slatepencil-min-w_0px"
            }
          >
            <Text weight="medium" overflow="ellipsis">
              {request.subject}
            </Text>
            {request.priority === "urgent" ? (
              <Tag color="orange" weight="medium" overflow="keep">
                Urgent
              </Tag>
            ) : null}
            {request.escalated ? (
              <Tag color="red" weight="medium" overflow="keep">
                Escalated
              </Tag>
            ) : null}
          </span>
        ),
      },
      {
        id: "type",
        label: "Type",
        icon: <IconTag />,
        width: 170,
        tone: "secondary",
        render: (request) => {
          const Icon = TYPE_ICONS[request.type];
          return (
            <span className={"slatepencil-d_flex slatepencil-ai_center slatepencil-gap_1.5"}>
              <Icon size="var(--t-icon-size-md)" color="var(--t-font-color-tertiary)" />
              <Text color="secondary">{typeLabel(request.type)}</Text>
            </span>
          );
        },
      },
      {
        id: "student",
        label: terms.person.one,
        icon: <IconSchool />,
        width: 180,
        tone: "secondary",
        render: (request) =>
          request.student ? (
            <Text color="secondary">
              {request.student.className
                ? `${request.student.name}, ${request.student.className}`
                : request.student.name}
            </Text>
          ) : (
            <Text color="tertiary">—</Text>
          ),
      },
      {
        id: "raised",
        label: "Raised by",
        icon: <IconUser />,
        width: 180,
        tone: "secondary",
        render: (request) => (
          <Text color="secondary" title={CHANNEL_LABELS[request.channel]}>
            {request.raisedBy.kind === "guardian"
              ? `${request.raisedBy.name} (${lower(terms.parent.one)})`
              : request.raisedBy.name}
          </Text>
        ),
      },
      {
        id: "due",
        label: "Due",
        icon: <IconCalendarTime />,
        width: 120,
        render: (request) => {
          const due = dueLabel(request, today);
          return due ? (
            <Text color={due.color}>{due.text}</Text>
          ) : (
            <Text color="secondary">{formatDayShort(request.dueOn)}</Text>
          );
        },
      },
      {
        id: "status",
        label: "Status",
        icon: <IconTag />,
        width: 120,
        render: (request) => <RequestStatusTag status={request.status} />,
      },
      {
        id: "assignee",
        label: "Handled by",
        icon: <IconUsers />,
        width: 160,
        tone: "secondary",
        render: (request) =>
          request.assignee ? (
            <Text color="secondary">{request.assignee.name}</Text>
          ) : (
            <Text color="tertiary">The queue</Text>
          ),
      },
    ],
    [today, terms],
  );

  return (
    <DataGrid
      label="Requests"
      storageKey="requests"
      columns={columns}
      rows={requests}
      rowName={(request) => `${requestLabel(request.number)}, ${request.subject}`}
      openId={openId}
      onOpen={onOpen}
      total={total}
      noun={total === 1 ? "request" : "requests"}
      hasMore={hasMore}
      onEndReached={onEndReached}
      pending={pending}
    />
  );
}
