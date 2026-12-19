import { useState } from "react";
import { isOpen, requestLabel, type PortalRequestDto } from "@/lib/domain/requests";
import { checkPath } from "@/lib/domain/certificates";
import { Button, Card, IconCertificate, Link, Text, Textarea } from "@repo/ui";

import { ConfirmDialog } from "@/routes/_components/dialogs/confirm-dialog";
import { formatDay, relativeTime } from "@/lib/time/dates";
import { lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";
import { useBusy } from "@/lib/ui/busy";
import { useFailureToast } from "@/lib/ui/failure-toast";
import {
  STATUS_COLORS,
  statusLabel,
  typeLabel,
} from "../../../_workspace/requests/_lib/presentation";
import { CardHeading } from "../shell/card-heading";
import { replyOnRequest, withdrawMyRequest } from "../../_lib/requests-api";
import { spanLabel } from "@/lib/time/dates";

/** A line of the conversation: the school's replies and decisions, and the parent's own words. */
const said = (update: PortalRequestDto["updates"][number]) =>
  update.kind === "raised" ? "Sent the request" : update.body;

/**
 * One request as the parent who sent it follows it: how it stands, what the school said, and a
 * box to reply while it is open.
 */
export function RequestCard({
  request,
  onChanged,
}: {
  request: PortalRequestDto;
  onChanged: (request: PortalRequestDto) => void;
}) {
  const fail = useFailureToast();
  const [reply, setReply] = useState("");
  const [withdrawing, setWithdrawing] = useState(false);
  const [busy, runBusy] = useBusy();
  const open = isOpen(request.status);
  const terms = useTerms();
  const place = lower(terms.institution.one);

  async function run(action: () => Promise<PortalRequestDto>) {
    await runBusy(async () => {
      try {
        onChanged(await action());
        setReply("");
        setWithdrawing(false);
      } catch (failure) {
        fail(failure);
      }
    });
  }

  const about = [
    requestLabel(request.number),
    typeLabel(request.type),
    request.student?.name,
    request.fromDate && request.toDate ? spanLabel(request.fromDate, request.toDate) : null,
  ]
    .filter(Boolean)
    .join(" · ");

  return (
    <Card.Root width="full">
      <Card.Content>
        <article
          aria-label={request.subject}
          className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_3"}
        >
          <CardHeading
            title={request.subject}
            about={about}
            tag={{ label: statusLabel(request.status), color: STATUS_COLORS[request.status] }}
          />
          {request.details ? (
            <Text
              color="secondary"
              render={
                <p
                  className={
                    "slatepencil-m_0 slatepencil-white-space_pre-wrap slatepencil-ov-wrap_break-word"
                  }
                />
              }
            >
              {request.details}
            </Text>
          ) : null}
          {request.certificates.length > 0 ? (
            <ul
              aria-label="Certificates issued"
              className={
                "slatepencil-li-s_none slatepencil-m_0 slatepencil-p_0 slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_1"
              }
            >
              {request.certificates.map((issued) => (
                <li
                  key={issued.number}
                  className={
                    "slatepencil-d_flex slatepencil-flex-wrap_wrap slatepencil-ai_center slatepencil-gap_2"
                  }
                >
                  <IconCertificate size="var(--t-icon-size-md)" aria-hidden />
                  <Text weight="medium">{`Issued as ${issued.number}`}</Text>
                  <Link href={checkPath(issued.code)}>Check it</Link>
                </li>
              ))}
            </ul>
          ) : null}
          <ol
            className={
              "slatepencil-li-s_none slatepencil-m_0 slatepencil-p_0 slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_2"
            }
          >
            {request.updates.map((update) => (
              <li
                key={update.id}
                className={
                  update.authorName === "You"
                    ? "slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_0.5 slatepencil-ps_3 slatepencil-border-inline-start-style_solid slatepencil-bd-s-w_selected slatepencil-bd-c_border.color.light"
                    : "slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_0.5 slatepencil-ps_3 slatepencil-border-inline-start-style_solid slatepencil-bd-s-w_selected slatepencil-bd-c_accent.accent9"
                }
              >
                <Text weight="medium">{update.authorName}</Text>
                <Text
                  render={
                    <p
                      className={
                        "slatepencil-m_0 slatepencil-white-space_pre-wrap slatepencil-ov-wrap_break-word"
                      }
                    />
                  }
                >
                  {said(update)}
                </Text>
                <Text color="tertiary" title={new Date(update.createdAt).toLocaleString()}>
                  {relativeTime(update.createdAt)}
                </Text>
              </li>
            ))}
          </ol>
          {open ? (
            <>
              <Text color="tertiary">{`The ${place} aims to answer by ${formatDay(request.dueOn)}.`}</Text>
              <form
                className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_2"}
                onSubmit={(event) => {
                  event.preventDefault();
                  if (reply.trim() !== "") void run(() => replyOnRequest(request.id, reply));
                }}
              >
                <Textarea
                  aria-label={`Reply on ${request.subject}`}
                  placeholder="Write a reply"
                  value={reply}
                  onValueChange={setReply}
                  resize="auto"
                  maxRows={6}
                  maxLength={2000}
                />
                <div
                  className={"slatepencil-d_flex slatepencil-jc_space-between slatepencil-gap_2"}
                >
                  <Button variant="ghost" onClick={() => setWithdrawing(true)}>
                    Withdraw
                  </Button>
                  <Button
                    type="submit"
                    variant="outline"
                    loading={busy}
                    disabled={reply.trim() === ""}
                  >
                    Reply
                  </Button>
                </div>
              </form>
            </>
          ) : null}
        </article>
      </Card.Content>
      <ConfirmDialog
        open={withdrawing}
        title="Withdraw this request?"
        body={`The ${place} stops working on it. You can always send a new one.`}
        confirmLabel="Withdraw"
        busy={busy}
        onCancel={() => setWithdrawing(false)}
        onConfirm={() => void run(() => withdrawMyRequest(request.id))}
      />
    </Card.Root>
  );
}
