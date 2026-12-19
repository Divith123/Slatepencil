import { useState } from "react";

import type { QuestionDetailDto, QuestionVersionDto } from "@/lib/domain/questions";
import { Button, IconCheck, IconEdit, InlineBanner, Text } from "@repo/ui";

import { useBusy } from "@/lib/ui/busy";
import { useFailureToast } from "@/lib/ui/failure-toast";
import { relativeTime } from "@/lib/time/dates";
import { fieldsFromVersion } from "../../_lib/bank/editor-state";
import { approveQuestion, returnQuestion } from "../../_lib/bank/questions-api";
import { QuestionEditor } from "./question-editor";
import { QuestionReader } from "./question-reader";
import { ReturnDialog } from "./return-dialog";

const SCROLLER =
  "slatepencil-d_flex slatepencil-min-h_0px slatepencil-flex_1 slatepencil-flex-d_column slatepencil-gap_4 slatepencil-ov-y_auto slatepencil-p_6 mdDown:slatepencil-p_4";

/**
 * The question as it stands: the editor while a draft is being written, the reading of it with the
 * review to do while it waits for a second person, and otherwise the version in force with the way
 * to start the next one.
 */
export function QuestionSheet({
  question,
  canEdit,
  canOversee,
  onChanged,
}: {
  question: QuestionDetailDto;
  canEdit: boolean;
  canOversee: boolean;
  onChanged: (next: QuestionDetailDto) => void;
}) {
  const fail = useFailureToast();
  const [busy, runBusy] = useBusy();
  const [revising, setRevising] = useState(false);
  const [returning, setReturning] = useState(false);

  const open = question.versions.find(
    (one) => one.status === "draft" || one.status === "in-review",
  );
  const approved = question.versions.find((one) => one.status === "approved");
  const retired = question.status === "retired";

  const review = (action: () => Promise<QuestionDetailDto>) =>
    runBusy(async () => {
      try {
        onChanged(await action());
        setReturning(false);
      } catch (failure) {
        setReturning(false);
        fail(failure);
      }
    });

  if (open?.status === "draft" && open.mayChange) {
    return (
      <>
        {open.reviewNote ? (
          <div className={"slatepencil-px_6 slatepencil-pt_4 mdDown:slatepencil-px_4"}>
            <InlineBanner placement="embedded" status="warning">
              {`${open.reviewedByName} sent it back: ${open.reviewNote}`}
            </InlineBanner>
          </div>
        ) : null}
        <QuestionEditor
          key={open.id}
          question={question}
          start={fieldsFromVersion(open)}
          hasDraft
          onChanged={onChanged}
          onCancel={() => undefined}
        />
      </>
    );
  }

  if (!open && revising && approved && canEdit && !retired) {
    return (
      <QuestionEditor
        key="next"
        question={question}
        start={fieldsFromVersion(approved)}
        hasDraft={false}
        onChanged={(next) => {
          setRevising(false);
          onChanged(next);
        }}
        onCancel={() => setRevising(false)}
      />
    );
  }

  const shown: QuestionVersionDto = open ?? approved ?? question.versions[0]!;

  return (
    <div className={SCROLLER}>
      {open?.status === "draft" ? (
        <InlineBanner placement="embedded" status="info">
          {`${open.createdByName} is writing the next version. Only they, or those who oversee the question bank, can change it.`}
        </InlineBanner>
      ) : null}

      {open?.status === "in-review" ? (
        <>
          <InlineBanner placement="embedded" status="info">
            {`Sent for review${open.submittedAt ? ` ${relativeTime(open.submittedAt)}` : ""} by ${open.submittedByName}. It is not in use until someone else approves it.`}
          </InlineBanner>
          {canOversee ? (
            <div
              className={
                "slatepencil-d_flex slatepencil-flex-wrap_wrap slatepencil-ai_center slatepencil-gap_2"
              }
            >
              <Button
                variant="solid"
                color="accent"
                loading={busy}
                startIcon={<IconCheck size="var(--t-icon-size-md)" />}
                onClick={() => void review(() => approveQuestion(question.id))}
              >
                Approve
              </Button>
              <Button disabled={busy} onClick={() => setReturning(true)}>
                Send back
              </Button>
              {open.ownWork ? (
                <Text color="tertiary">
                  You wrote or sent this, so another person should approve it. The founder may
                  approve their own work when nobody else holds that right.
                </Text>
              ) : null}
            </div>
          ) : (
            <Text color="tertiary">
              Those who oversee the question bank approve it or send it back with a note.
            </Text>
          )}
        </>
      ) : null}

      {!open && retired ? (
        <InlineBanner placement="embedded" status="neutral">
          This question is retired. Papers already drawn keep it. Put it back in use to revise it.
        </InlineBanner>
      ) : null}

      <QuestionReader version={shown} />

      {!open && !retired && canEdit && approved ? (
        <div>
          <Button
            startIcon={<IconEdit size="var(--t-icon-size-md)" />}
            onClick={() => setRevising(true)}
          >
            Revise this question
          </Button>
          <Text color="tertiary" className={"slatepencil-mt_2"}>
            {`Version ${approved.version} stays in force until the new one is approved.`}
          </Text>
        </div>
      ) : null}

      <ReturnDialog
        open={returning}
        busy={busy}
        onSubmit={(note) => void review(() => returnQuestion(question.id, note))}
        onClose={() => setReturning(false)}
      />
    </div>
  );
}
