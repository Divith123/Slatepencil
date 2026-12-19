import { useState } from "react";
import { useRouter } from "@/lib/nav";

import { Button, IconBook, IconPencilRuler, IconTask, Text } from "@repo/ui";

import { ConfirmDialog } from "@/routes/_components/dialogs/confirm-dialog";
import { PanelPlaceholder } from "@/routes/_components/records/layout/panel-placeholder";
import { AsideTabsPage } from "@/routes/_components/layout/module/aside-tabs-page";
import { useFailureToast } from "@/lib/ui/failure-toast";
import { lower } from "@/lib/institution/terms";
import { PageActions } from "@/lib/shell/page-actions";
import { usePageTitle } from "@/lib/shell/page-title";
import { useTerms } from "@/lib/institution/terms-context";
import { publishHint } from "../../_lib/format";
import { useExam } from "../../_lib/use-exam";
import { ExamDetails } from "./exam-details";
import { MarksSheetView } from "./marks-sheet";
import { ResultsSheetView } from "./results-sheet";
import { SubjectsSheetView } from "./subjects-sheet";
import { useBusy } from "@/lib/ui/busy";

/**
 * One exam on a page: its details and how the marking stands on the left, and on the right the
 * marks sheet, the results and the subjects examined. Where the screen is narrow the details are a tab.
 */
export function ExamPage({
  examId,
  canEdit,
  initialTab,
}: {
  examId: string;
  canEdit: boolean;
  initialTab?: string;
}) {
  const terms = useTerms();
  const router = useRouter();
  const fail = useFailureToast();
  const record = useExam(examId);
  const { exam } = record;
  const [asking, setAsking] = useState(false);
  const [busy, runBusy] = useBusy();
  usePageTitle(exam ? `${exam.name}, ${exam.className}` : undefined);

  if (!exam) {
    return record.failed ? (
      <div
        className={
          "slatepencil-d_flex slatepencil-flex-d_column slatepencil-ai_flex-start slatepencil-gap_3 slatepencil-p_6"
        }
      >
        <Text color="danger" role="alert">
          {record.failed}
        </Text>
        <Button onClick={() => router.push("/exams")}>Back to {lower(terms.exam.many)}</Button>
      </div>
    ) : (
      <PanelPlaceholder error={null} />
    );
  }

  const published = exam.status === "published";
  const editable = canEdit && !published && !exam.locked;
  const blocked = publishHint(exam.progress, {
    subject: lower(terms.subject.many),
    person: lower(terms.person.many),
  });

  async function confirmPublish() {
    await runBusy(async () => {
      try {
        await record.publish();
        setAsking(false);
      } catch (failure) {
        fail(failure);
      }
    });
  }

  return (
    <>
      {canEdit && !exam.locked ? (
        <PageActions>
          {published ? (
            <Button onClick={() => void record.unpublish().catch(fail)}>Take back to draft</Button>
          ) : (
            <Button
              variant="solid"
              color="accent"
              disabled={blocked !== null}
              onClick={() => setAsking(true)}
            >
              Publish results
            </Button>
          )}
        </PageActions>
      ) : null}
      <AsideTabsPage
        label={terms.exam.one}
        initialTab={initialTab}
        aside={<ExamDetails exam={exam} record={record} canEdit={canEdit} />}
        tabs={[
          {
            id: "marks",
            label: "Marks",
            icon: IconPencilRuler,
            content: (
              <MarksSheetView
                exam={exam}
                editable={editable}
                onChanged={() => void record.refresh()}
              />
            ),
          },
          {
            id: "results",
            label: "Results",
            icon: IconTask,
            content: <ResultsSheetView exam={exam} />,
          },
          {
            id: "subjects",
            label: terms.subject.many,
            icon: IconBook,
            content: <SubjectsSheetView exam={exam} record={record} editable={editable} />,
          },
        ]}
      />
      <ConfirmDialog
        open={asking}
        title="Publish these results?"
        body={`${terms.parent.many} will be able to see the results of ${exam.name} for ${exam.className}. You can take them back to a draft to correct a mark.`}
        confirmLabel="Publish"
        busy={busy}
        onCancel={() => setAsking(false)}
        onConfirm={() => void confirmPublish()}
      />
    </>
  );
}
