import { useState } from "react";
import { useRouter } from "@/lib/nav";

import type { QuestionDetailDto } from "@/lib/domain/questions";
import {
  Button,
  IconBook,
  IconCalendar,
  IconCheck,
  IconClock,
  IconFile,
  IconLayers,
  IconNumber9,
  IconQuestion,
  IconTarget,
  PropertyList,
  Tag,
} from "@repo/ui";

import { ConfirmDialog } from "@/routes/_components/dialogs/confirm-dialog";
import { AsideTabsPage } from "@/routes/_components/layout/module/aside-tabs-page";
import { useTerms } from "@/lib/institution/terms-context";
import { usePageTitle } from "@/lib/shell/page-title";
import { relativeTime } from "@/lib/time/dates";
import { useBusy } from "@/lib/ui/busy";
import { useFailureToast } from "@/lib/ui/failure-toast";
import { DIFFICULTY_COLORS, DIFFICULTY_LABELS, VERSION_STATUS, oneLine } from "../../_lib/format";
import { plural } from "@/lib/format/plural";
import { reinstateQuestion, removeQuestion, retireQuestion } from "../../_lib/bank/questions-api";
import { AsideHeading } from "@/routes/_components/records/layout/aside-heading";
import { HistorySheet } from "./history-sheet";
import { QuestionSheet } from "./question-sheet";
import { UsageSheet } from "./usage-sheet";
import { VersionsSheet } from "./versions-sheet";

/**
 * One question: what it is on the left, and on the right the question itself (written, reviewed or
 * revised here), every version of it, what happened to it, and the papers that drew it.
 */
export function QuestionPage({
  initial,
  initialTab,
  canEdit,
  canOversee,
}: {
  initial: QuestionDetailDto;
  initialTab?: string;
  canEdit: boolean;
  canOversee: boolean;
}) {
  const terms = useTerms();
  const router = useRouter();
  const fail = useFailureToast();
  const [busy, runBusy] = useBusy();
  const [question, setQuestion] = useState(initial);
  const [asking, setAsking] = useState<"retire" | "remove" | null>(null);

  const stem = oneLine(question.latest.stem);
  const title = stem === "" ? "Question not written yet" : stem;
  usePageTitle(title.length > 60 ? `${title.slice(0, 57)}...` : title);

  const retired = question.status === "retired";
  const neverApproved = question.versions.every(
    (one) => one.status !== "approved" && one.status !== "superseded",
  );
  const latest = VERSION_STATUS[question.latest.status];

  const run = (action: () => Promise<QuestionDetailDto>) =>
    runBusy(async () => {
      try {
        setQuestion(await action());
        setAsking(null);
      } catch (failure) {
        setAsking(null);
        fail(failure);
      }
    });

  const remove = () =>
    runBusy(async () => {
      try {
        await removeQuestion(question.id);
        router.push("/questions");
      } catch (failure) {
        setAsking(null);
        fail(failure);
      }
    });

  const aside = (
    <>
      <AsideHeading title={title}>
        {retired ? (
          <Tag color="gray" weight="medium">
            Retired
          </Tag>
        ) : (
          <Tag color={latest.color} weight="medium">
            {latest.label}
          </Tag>
        )}
        <Tag color={DIFFICULTY_COLORS[question.difficulty]} weight="medium">
          {DIFFICULTY_LABELS[question.difficulty]}
        </Tag>
      </AsideHeading>
      <PropertyList.Root>
        <PropertyList.Property icon={<IconBook />} label={terms.subject.one}>
          {question.subjectName}
        </PropertyList.Property>
        <PropertyList.Property icon={<IconTarget />} label="Level">
          {DIFFICULTY_LABELS[question.difficulty]}
        </PropertyList.Property>
        <PropertyList.Property icon={<IconNumber9 />} label="Marks">
          {String(question.marks)}
        </PropertyList.Property>
        <PropertyList.Property icon={<IconCheck />} label="In force">
          {question.approvedVersion === null
            ? "Not approved yet"
            : `Version ${question.approvedVersion}`}
        </PropertyList.Property>
        <PropertyList.Property icon={<IconFile />} label="Used in">
          {question.uses === 0 ? "No paper yet" : plural(question.uses, "paper")}
        </PropertyList.Property>
        <PropertyList.Property icon={<IconCalendar />} label="Changed">
          {relativeTime(question.updatedAt)}
        </PropertyList.Property>
      </PropertyList.Root>
      {canOversee ? (
        <div
          className={
            "slatepencil-d_flex slatepencil-flex-d_column slatepencil-ai_flex-start slatepencil-gap_1 slatepencil-p_3"
          }
        >
          {retired || question.approvedVersion !== null ? (
            <Button
              variant="ghost"
              disabled={busy}
              onClick={() =>
                retired ? void run(() => reinstateQuestion(question.id)) : setAsking("retire")
              }
            >
              {retired ? "Put back in use" : "Take out of use"}
            </Button>
          ) : null}
          {neverApproved ? (
            <Button
              variant="ghost"
              color="danger"
              disabled={busy}
              onClick={() => setAsking("remove")}
            >
              Remove question
            </Button>
          ) : null}
        </div>
      ) : null}
    </>
  );

  return (
    <>
      <AsideTabsPage
        label="Question"
        initialTab={initialTab}
        aside={aside}
        tabs={[
          {
            id: "question",
            label: "Question",
            icon: IconQuestion,
            content: (
              <QuestionSheet
                question={question}
                canEdit={canEdit}
                canOversee={canOversee}
                onChanged={setQuestion}
              />
            ),
          },
          {
            id: "versions",
            label: "Versions",
            icon: IconLayers,
            content: <VersionsSheet question={question} />,
          },
          {
            id: "history",
            label: "History",
            icon: IconClock,
            content: <HistorySheet question={question} />,
          },
          {
            id: "used",
            label: "Used in",
            icon: IconFile,
            content: <UsageSheet question={question} />,
          },
        ]}
      />
      <ConfirmDialog
        open={asking === "retire"}
        title="Take this question out of use?"
        body="New papers will not draw it. Papers already drawn keep it, and you can put it back in use at any time."
        confirmLabel="Take out of use"
        busy={busy}
        onCancel={() => setAsking(null)}
        onConfirm={() => void run(() => retireQuestion(question.id))}
      />
      <ConfirmDialog
        open={asking === "remove"}
        title="Remove this question?"
        body="It was never approved, so it goes with its drafts and its history."
        confirmLabel="Remove"
        tone="danger"
        busy={busy}
        onCancel={() => setAsking(null)}
        onConfirm={() => void remove()}
      />
    </>
  );
}
