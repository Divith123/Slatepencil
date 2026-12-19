import { useMemo } from "react";
import { useRouter } from "@/lib/nav";

import { DataGrid } from "@/routes/_components/data-grid/data-grid";
import { sortOptions } from "@/routes/_components/data-grid/grid-types";
import { EmptyList } from "@/routes/_components/lists/states/empty-list";
import { ListFallback } from "@/routes/_components/lists/states/list-message";
import {
  NewRecordButton,
  RecordListLayout,
  ViewName,
} from "@/routes/_components/records/layout/record-list-layout";
import { useListRemoval } from "@/routes/_components/lists/managed/use-list-removal";
import { lower } from "@/lib/institution/terms";
import { useRecordPanel, useSelection } from "@/lib/lists/record-list";
import { useTerms } from "@/lib/institution/terms-context";
import { deleteExams } from "../_lib/exams-api";
import type { Exam, ExamYear } from "../_lib/types";
import { useExamList } from "../_lib/use-exam-list";
import { useExamColumns } from "./exam-columns";
import { ExamFilterChips, ExamFilters } from "./exam-filters";
import { NewExamPanel } from "./new-exam-panel";
import type { SchoolClass } from "@/lib/directory/classes";

export function ExamsView({
  initial,
  classes,
  years,
  canEdit,
  canDelete,
}: {
  initial: { exams: Exam[]; total: number };
  classes: SchoolClass[];
  years: { years: ExamYear[]; currentId: string | null };
  canEdit: boolean;
  canDelete: boolean;
}) {
  const terms = useTerms();
  const router = useRouter();
  const list = useExamList(initial, years.currentId ?? "");
  const selection = useSelection();
  const { panel, setPanel, shown, closePanel } = useRecordPanel<"new">(null);

  const { exams, total, query } = list;
  const columns = useExamColumns(canEdit, list.patch);
  const sorts = useMemo(() => sortOptions(columns), [columns]);
  // The full "no exams yet" screen is for an institution that has none in any year. When only the
  // year on show is empty, the list stays, so the year picker can still reach the others.
  const none = years.years.every((year) => year.exams === 0);
  const picked = selection.of(exams.map((item) => item.id));
  const empty =
    total === 0 &&
    none &&
    query.q === "" &&
    query.status === "" &&
    query.classId === "" &&
    !list.loading;
  const one = lower(terms.exam.one);
  const many = lower(terms.exam.many);

  const removal = useListRemoval({
    remove: deleteExams,
    onRemoved: (ids) => {
      list.remove(ids);
      selection.remove(ids);
    },
    success: (count) => (count === 1 ? `${terms.exam.one} deleted` : `${count} ${many} deleted`),
  });
  const deleteTarget = exams.find((item) => item.id === removal.asking?.[0]);

  return (
    <RecordListLayout
      actions={
        canEdit ? (
          <NewRecordButton label={`New ${one}`} onClick={() => setPanel("new")} />
        ) : undefined
      }
      empty={
        empty ? (
          <EmptyList
            mascot="wizard"
            title={`No ${many} yet`}
            description={
              canEdit
                ? `Set up an ${one} for the ${lower(terms.group.many)} sitting it, enter the marks, and publish the results when they are complete.`
                : `${terms.exam.many} appear here once they are set up.`
            }
            actions={[canEdit && { label: `Set up an ${one}`, onClick: () => setPanel("new") }]}
          />
        ) : undefined
      }
      viewBar={{
        "aria-label": `${terms.exam.many} view`,
        start: <ViewName name={`All ${many}`} count={total.toLocaleString("en-US")} />,
        end: <ExamFilters list={list} classes={classes} years={years.years} sorts={sorts} />,
        details:
          query.status !== "" || query.classId !== "" || query.yearId !== "" ? (
            <ExamFilterChips list={list} classes={classes} years={years.years} />
          ) : undefined,
      }}
      selection={{
        count: picked.chosen.length,
        label: `Selected ${many}`,
        onDelete: canDelete ? () => removal.ask(picked.chosen) : undefined,
        onClear: selection.clear,
      }}
      panel={{
        open: panel !== null,
        label: `New ${one}`,
        content:
          shown === "new" ? (
            <NewExamPanel
              classes={classes}
              initialClassId={query.classId || undefined}
              onClose={closePanel}
              onCreated={(created) => {
                void list.reload();
                const [first] = created;
                if (created.length === 1 && first) router.push(`/exams/${first.id}`);
                else closePanel();
              }}
            />
          ) : null,
      }}
      confirm={removal.dialog(
        removal.asking?.length === 1 ? `Delete ${one}` : `Delete ${many}`,
        removal.asking?.length === 1
          ? `${deleteTarget ? `${deleteTarget.name} for ${deleteTarget.className}` : `This ${one}`} will be deleted, with every mark entered for it.`
          : `${removal.asking?.length ?? 0} ${many} will be deleted, with every mark entered for them.`,
      )}
    >
      {exams.length === 0 && !list.loading ? (
        <ListFallback
          error={list.error}
          noMatch={
            query.yearId !== "" && query.q === "" && query.status === "" && query.classId === ""
              ? `No ${many} in ${years.years.find((year) => year.id === query.yearId)?.name ?? "this year"} yet.`
              : `No ${many} match this search.`
          }
        />
      ) : (
        <DataGrid
          label={terms.exam.many}
          storageKey="exams"
          columns={columns}
          rows={exams}
          rowName={(exam) => `${exam.name}, ${exam.className}`}
          selection={canDelete ? picked : undefined}
          selectLabel={`Select all ${many}`}
          onOpen={(id) => router.push(`/exams/${id}`)}
          sort={query.sort}
          defaultSort="class"
          onSortChange={(sort) => list.setFilter("sort", sort)}
          total={total}
          noun={total === 1 ? one : many}
          hasMore={exams.length < total}
          pending={list.loading}
          onEndReached={list.loadMore}
          onAdd={canEdit ? () => setPanel("new") : undefined}
        />
      )}
    </RecordListLayout>
  );
}
