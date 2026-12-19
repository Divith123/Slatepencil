import { useRouter } from "@/lib/nav";

import type { QuestionListDto, QuestionTagDto } from "@/lib/domain/questions";

import { DataGrid } from "@/routes/_components/data-grid/data-grid";
import { EmptyList } from "@/routes/_components/lists/states/empty-list";
import { ListFallback } from "@/routes/_components/lists/states/list-message";
import { StatStrip } from "@/routes/_components/lists/controls/stat-strip";
import {
  NewRecordButton,
  RecordListLayout,
  ViewName,
} from "@/routes/_components/records/layout/record-list-layout";
import { usePhrase } from "@/lib/institution/terms-context";
import { useRecordPanel } from "@/lib/lists/record-list";
import { useQuestionList } from "../../_lib/bank/use-question-list";
import type { SubjectChoice } from "../../_lib/types";
import { NewQuestionPanel } from "./new-question-panel";
import { useQuestionColumns } from "./question-columns";
import { QuestionFilterChips, QuestionFilters } from "./question-filters";

/** The questions of the bank: what is ready to draw, what waits for review, and what is still being written. */
export function QuestionsView({
  initial,
  subjects,
  tags,
  canEdit,
}: {
  initial: QuestionListDto;
  subjects: SubjectChoice[];
  tags: QuestionTagDto[];
  canEdit: boolean;
}) {
  const router = useRouter();
  const say = usePhrase();
  const list = useQuestionList(initial);
  const columns = useQuestionColumns();
  const { panel, setPanel, shown, closePanel } = useRecordPanel<"new">(null);

  const { questions, total, counts, query } = list;
  const narrowed = Object.values(list.filters).some((value) => value !== "") || query.q !== "";
  const empty = total === 0 && !narrowed && !list.loading && !list.error;

  return (
    <RecordListLayout
      actions={
        canEdit && subjects.length > 0 ? (
          <NewRecordButton label="New question" onClick={() => setPanel("new")} />
        ) : undefined
      }
      empty={
        empty ? (
          subjects.length === 0 ? (
            <EmptyList
              mascot="scientist"
              title={say("Add {a subject} first")}
              description={say(
                "Questions belong to {a subject}, and papers are drawn from the questions of one {subject}.",
              )}
              actions={[{ label: say("Add {a subject}"), href: "/timetable/subjects" }]}
            />
          ) : (
            <EmptyList
              mascot="tv"
              title="No questions yet"
              description={
                canEdit
                  ? "Write multiple-choice questions, have a second person approve them, then draw papers from them with a blueprint."
                  : "Questions appear here once they are written."
              }
              actions={[canEdit && { label: "Write a question", onClick: () => setPanel("new") }]}
            />
          )
        ) : undefined
      }
      lead={
        <StatStrip
          stats={[
            {
              label: "Ready to draw",
              value: counts.approved.toLocaleString("en-US"),
              hint: "Approved and in use",
            },
            {
              label: "Waiting for review",
              value: counts.inReview.toLocaleString("en-US"),
              hint: "A second person decides",
            },
            {
              label: "Being written",
              value: counts.drafts.toLocaleString("en-US"),
              hint: "Drafts not yet sent",
            },
            { label: "Out of use", value: counts.retired.toLocaleString("en-US") },
          ]}
        />
      }
      viewBar={{
        "aria-label": "Questions view",
        start: <ViewName name="Questions" count={total.toLocaleString("en-US")} />,
        end: <QuestionFilters list={list} subjects={subjects} tags={tags.map((one) => one.tag)} />,
        details: narrowed ? <QuestionFilterChips list={list} subjects={subjects} /> : undefined,
      }}
      panel={{
        open: panel !== null,
        label: "New question",
        content:
          shown === "new" ? (
            <NewQuestionPanel
              subjects={subjects}
              initialSubjectId={list.filters.subjectId || undefined}
              onClose={closePanel}
              onCreated={(created) => router.push(`/questions/${created.id}?tab=question`)}
            />
          ) : null,
      }}
    >
      {questions.length === 0 && !list.loading ? (
        <ListFallback
          error={list.error}
          noMatch={
            narrowed ? "No questions match these filters." : "There are no questions to show."
          }
        />
      ) : (
        <DataGrid
          label="Questions"
          storageKey="questions"
          columns={columns}
          rows={questions}
          rowName={(row) => row.latest.stem || "Question not written yet"}
          onOpen={(id) => router.push(`/questions/${id}`)}
          total={total}
          noun={total === 1 ? "question" : "questions"}
          hasMore={questions.length < total}
          pending={list.loading}
          onEndReached={list.loadMore}
          onAdd={canEdit && subjects.length > 0 ? () => setPanel("new") : undefined}
        />
      )}
    </RecordListLayout>
  );
}
