import { useCallback, useEffect, useState } from "react";
import { REQUEST_TYPES, type RequestDetailDto } from "@/lib/domain/requests";
import {
  Chip,
  Heading,
  IconCalendar,
  IconCalendarTime,
  IconCheck,
  IconSchool,
  IconTag,
  IconUser,
  IconUsers,
  PropertyList,
  SidePanel,
  Tag,
  Text,
} from "@repo/ui";

import { ConfirmDialog } from "@/routes/_components/dialogs/confirm-dialog";
import { PanelPlaceholder } from "@/routes/_components/records/layout/panel-placeholder";
import { RecordPanelTopBar } from "@/routes/_components/records/layout/record-panel-top-bar";
import { RecordProperties, SelectProperty } from "@/routes/_components/records/record-properties";
import { formatDay, formatDayShort } from "@/lib/time/dates";
import { lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";
import { useBusy } from "@/lib/ui/busy";
import { useFailureToast } from "@/lib/ui/failure-toast";
import { CHANNEL_LABELS, dueLabel, requestLabel, typeLabel } from "../../_lib/presentation";
import { assignRequest, fetchHandlers, fetchRequest, removeRequest } from "../../_lib/requests-api";
import { RequestCertificates } from "./request-certificates";
import { RequestDecision } from "./request-decision";
import { RequestStatusTag } from "./request-tags";
import { RequestTimeline } from "./request-timeline";
import { spanLabel } from "@/lib/time/dates";

/**
 * One request, opened from a queue: what was asked and by whom, who handles it, what can be done
 * with it now, and everything that happened to it. Every change comes back as the whole request.
 */
export function RequestPanel({
  id,
  today,
  canPrepareCertificates,
  onChanged,
  onRemoved,
  onClose,
}: {
  id: string;
  today: string;
  /** Whether the person may prepare a certificate, for a request that asks for one. */
  canPrepareCertificates: boolean;
  onChanged: (request: RequestDetailDto) => void;
  onRemoved: () => void;
  onClose: () => void;
}) {
  const terms = useTerms();
  const fail = useFailureToast();
  const [request, setRequest] = useState<RequestDetailDto | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [handlers, setHandlers] = useState<{ id: string; name: string }[]>([]);
  const [removing, setRemoving] = useState(false);
  const [busy, runBusy] = useBusy();

  useEffect(() => {
    const controller = new AbortController();
    fetchRequest(id, controller.signal)
      .then(setRequest)
      .catch((failure: unknown) => {
        if (!controller.signal.aborted) {
          setError(
            failure instanceof Error ? failure.message : "This request could not be opened.",
          );
        }
      });
    return () => controller.abort();
  }, [id]);

  const handles = request?.can.handle ?? false;
  useEffect(() => {
    if (!handles) return;
    let current = true;
    fetchHandlers()
      .then((list) => {
        if (current) setHandlers(list);
      })
      .catch(() => undefined);
    return () => {
      current = false;
    };
  }, [handles]);

  const apply = useCallback(
    (next: RequestDetailDto) => {
      setRequest(next);
      onChanged(next);
    },
    [onChanged],
  );

  if (!request) {
    return (
      <>
        <RecordPanelTopBar chip={<Chip variant="soft">Request</Chip>} onClose={onClose} />
        <SidePanel.Body>
          <PanelPlaceholder error={error} />
        </SidePanel.Body>
      </>
    );
  }

  const type = REQUEST_TYPES[request.type];
  const due = dueLabel(request, today);
  const assignees =
    request.assignee && !handlers.some((one) => one.id === request.assignee?.id)
      ? [request.assignee, ...handlers]
      : handlers;

  async function confirmRemove() {
    await runBusy(async () => {
      try {
        await removeRequest(id);
        setRemoving(false);
        onRemoved();
      } catch (failure) {
        fail(failure);
      }
    });
  }

  return (
    <>
      <RecordPanelTopBar
        chip={<Chip variant="soft">{requestLabel(request.number)}</Chip>}
        open={
          request.student
            ? {
                href: `/students/${request.student.id}`,
                label: `Open the ${lower(terms.person.one)}'s record`,
              }
            : undefined
        }
        menu={
          request.can.remove
            ? {
                optionsLabel: "Request options",
                deleteLabel: "Delete request",
                onDelete: () => setRemoving(true),
              }
            : undefined
        }
        onClose={onClose}
      />
      <SidePanel.Body>
        <div
          className={
            "slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_2 slatepencil-p_3"
          }
        >
          <Heading level={2} size="lg">
            {request.subject}
          </Heading>
          <div className={"slatepencil-d_flex slatepencil-flex-wrap_wrap slatepencil-gap_1.5"}>
            <RequestStatusTag status={request.status} />
            {request.priority === "urgent" ? (
              <Tag color="orange" weight="medium">
                Urgent
              </Tag>
            ) : null}
            {request.escalated ? (
              <Tag color="red" weight="medium">
                Escalated
              </Tag>
            ) : null}
            {type.confidential ? (
              <Tag color="gray" weight="medium">
                Confidential
              </Tag>
            ) : null}
          </div>
        </div>
        <RecordProperties disabled={!handles} onError={fail}>
          <PropertyList.Property icon={<IconTag />} label="Type">
            {typeLabel(request.type)}
          </PropertyList.Property>
          <PropertyList.Property
            icon={<IconSchool />}
            label={terms.person.one}
            placeholder={`Not about one ${lower(terms.person.one)}`}
          >
            {request.student
              ? [request.student.name, request.student.className].filter(Boolean).join(", ")
              : null}
          </PropertyList.Property>
          {request.fromDate && request.toDate ? (
            <PropertyList.Property icon={<IconCalendar />} label="Days">
              {spanLabel(request.fromDate, request.toDate)}
            </PropertyList.Property>
          ) : null}
          <PropertyList.Property icon={<IconUser />} label="Raised by">
            {`${request.raisedBy.name}${request.raisedBy.kind === "guardian" ? ` (${lower(terms.parent.one)})` : ""}, ${CHANNEL_LABELS[request.channel].toLowerCase()}`}
          </PropertyList.Property>
          <PropertyList.Property icon={<IconCalendar />} label="Raised on">
            {formatDay(request.createdAt.slice(0, 10))}
          </PropertyList.Property>
          <PropertyList.Property icon={<IconCalendarTime />} label="Due">
            {due ? (
              <Text color={due.color}>{`${due.text}, ${formatDayShort(request.dueOn)}`}</Text>
            ) : (
              formatDayShort(request.dueOn)
            )}
          </PropertyList.Property>
          <SelectProperty
            icon={<IconUsers />}
            label="Handled by"
            placeholder="The queue"
            value={request.assignee?.id ?? null}
            options={assignees.map((one) => ({ value: one.id, label: one.name }))}
            noneLabel="Back to the queue"
            onSave={async (next) => apply(await assignRequest(id, next))}
          />
          {request.decidedByName ? (
            <PropertyList.Property icon={<IconCheck />} label="Closed by">
              {request.decidedByName}
            </PropertyList.Property>
          ) : null}
        </RecordProperties>
        {request.details ? (
          <div className={"slatepencil-px_3 slatepencil-py_2"}>
            <Text render={<p className={"slatepencil-white-space_pre-wrap slatepencil-m_0"} />}>
              {request.details}
            </Text>
          </div>
        ) : null}
        {request.type === "certificate" ? (
          <RequestCertificates request={request} canPrepare={canPrepareCertificates} />
        ) : null}
        <RequestDecision request={request} onChanged={apply} />
        <RequestTimeline request={request} onChanged={apply} />
      </SidePanel.Body>
      <ConfirmDialog
        open={removing}
        title={`Delete ${requestLabel(request.number)}?`}
        body={
          request.status === "approved" && request.type === "leave"
            ? "Its timeline goes with it, and the leave it marked on the register is taken back."
            : "Its timeline goes with it. Withdrawing or resolving it keeps the record instead."
        }
        confirmLabel="Delete"
        tone="danger"
        busy={busy}
        onCancel={() => setRemoving(false)}
        onConfirm={() => void confirmRemove()}
      />
    </>
  );
}
