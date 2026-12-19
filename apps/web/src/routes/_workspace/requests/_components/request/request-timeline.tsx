import { useState } from "react";
import { isOpen, type RequestDetailDto, type RequestUpdateDto } from "@/lib/domain/requests";
import {
  Button,
  DetailSection,
  IconArrowUp,
  IconComment,
  IconLock,
  IconPlus,
  IconTag,
  IconUsers,
  SegmentedControl,
  Tag,
  Text,
  Textarea,
  type IconComponent,
} from "@repo/ui";

import { TimelineItem } from "@/routes/_components/records/activity/tabs/timeline-item";
import { lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";
import { useBusy } from "@/lib/ui/busy";
import { useFailureToast } from "@/lib/ui/failure-toast";
import { commentOnRequest } from "../../_lib/requests-api";

const ICONS: Record<RequestUpdateDto["kind"], IconComponent> = {
  raised: IconPlus,
  comment: IconComment,
  status: IconTag,
  assigned: IconUsers,
  escalated: IconArrowUp,
};

const VOICES = [
  { value: "reply", label: "Reply" },
  { value: "note", label: "Staff note" },
] as const;

/** What a line of the timeline says after the name, and the text under it, if any. */
function lineOf(update: RequestUpdateDto): { said: string; body: string } {
  switch (update.kind) {
    case "raised":
      return { said: "raised the request", body: "" };
    case "comment":
      return { said: update.internal ? "left a note" : "replied", body: update.body };
    case "escalated":
      return { said: "escalated it", body: update.body === "Escalated" ? "" : update.body };
    default:
      // "Approved", "Declined: the reason", "Handed to Ms Rao": a sentence once lower-cased.
      return { said: update.body.charAt(0).toLowerCase() + update.body.slice(1), body: "" };
  }
}

function Entry({ update }: { update: RequestUpdateDto }) {
  const { said, body } = lineOf(update);
  return (
    <TimelineItem icon={ICONS[update.kind]} at={update.createdAt}>
      <Text render={<span className={"slatepencil-ov-wrap_break-word"} />}>
        <Text weight="medium" render={<span />}>
          {update.authorName}
        </Text>{" "}
        <Text color="secondary" render={<span />}>
          {said}
        </Text>
        {update.internal ? (
          <>
            {" "}
            <Tag color="gray">Staff only</Tag>
          </>
        ) : null}
      </Text>
      {body ? (
        <Text
          render={
            <p
              className={
                "slatepencil-white-space_pre-wrap slatepencil-m_0 slatepencil-ov-wrap_break-word"
              }
            />
          }
        >
          {body}
        </Text>
      ) : null}
    </TimelineItem>
  );
}

/**
 * Everything that happened to a request, oldest first, and a box to add to it. A reply reaches
 * the parent when they raised it in the portal; a staff note never leaves the school.
 */
export function RequestTimeline({
  request,
  onChanged,
}: {
  request: RequestDetailDto;
  onChanged: (request: RequestDetailDto) => void;
}) {
  const terms = useTerms();
  const fail = useFailureToast();
  const [text, setText] = useState("");
  const [voice, setVoice] = useState<"reply" | "note">("reply");
  const [busy, runBusy] = useBusy();
  const fromPortal = request.raisedBy.kind === "guardian";

  async function send() {
    await runBusy(async () => {
      try {
        onChanged(await commentOnRequest(request.id, text, voice === "note"));
        setText("");
      } catch (failure) {
        fail(failure);
      }
    });
  }

  return (
    <DetailSection title="Timeline" count={request.updates.length}>
      <ol className={"slatepencil-li-s_none slatepencil-m_0 slatepencil-px_3"}>
        {request.updates.map((update) => (
          <Entry key={update.id} update={update} />
        ))}
      </ol>
      {isOpen(request.status) || request.can.handle ? (
        <form
          className={
            "slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_2 slatepencil-p_3"
          }
          onSubmit={(event) => {
            event.preventDefault();
            if (text.trim() !== "") void send();
          }}
        >
          <Textarea
            aria-label={voice === "note" ? "Staff note" : "Reply"}
            placeholder={
              voice === "note"
                ? "Only the team reads this"
                : fromPortal
                  ? `The ${lower(terms.parent.one)} reads this in the portal`
                  : "Add a comment"
            }
            value={text}
            onValueChange={setText}
            resize="auto"
            maxRows={8}
            maxLength={2000}
          />
          <div
            className={
              "slatepencil-d_flex slatepencil-ai_center slatepencil-jc_space-between slatepencil-gap_2"
            }
          >
            <SegmentedControl
              aria-label="Who reads it"
              value={voice}
              onValueChange={(next) => setVoice(next === "note" ? "note" : "reply")}
              options={VOICES}
            />
            <Button
              type="submit"
              variant="solid"
              color="accent"
              loading={busy}
              disabled={text.trim() === ""}
              startIcon={voice === "note" ? <IconLock size="var(--t-icon-size-md)" /> : undefined}
            >
              {voice === "note" ? "Add note" : "Send"}
            </Button>
          </div>
        </form>
      ) : null}
    </DetailSection>
  );
}
