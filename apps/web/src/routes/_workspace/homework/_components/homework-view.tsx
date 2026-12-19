import { useRouter } from "@/lib/nav";

import { DataGrid } from "@/routes/_components/data-grid/data-grid";
import { EmptyList } from "@/routes/_components/lists/states/empty-list";
import { ListFallback } from "@/routes/_components/lists/states/list-message";
import { StatStrip } from "@/routes/_components/lists/controls/stat-strip";
import { useListRemoval } from "@/routes/_components/lists/managed/use-list-removal";
import {
  NewRecordButton,
  RecordListLayout,
  ViewName,
} from "@/routes/_components/records/layout/record-list-layout";
import { useRecordPanel, useSelection } from "@/lib/lists/record-list";
import { lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";
import { deleteHomework } from "../_lib/homework-api";
import type { Homework, HomeworkCounts, SubjectChoice } from "../_lib/types";
import { useHomeworkList } from "../_lib/use-homework-list";
import { useHomeworkColumns } from "./homework-columns";
import { HomeworkFilterChips, HomeworkFilters } from "./homework-filters";
import { NewHomeworkPanel } from "./new-homework-panel";
import type { SchoolClass } from "@/lib/directory/classes";

export function HomeworkView({
  initial,
  counts,
  classes,
  subjects,
  canEdit,
  canDelete,
}: {
  initial: { assignments: Homework[]; total: number };
  counts: HomeworkCounts;
  classes: SchoolClass[];
  subjects: SubjectChoice[];
  canEdit: boolean;
  canDelete: boolean;
}) {
  const router = useRouter();
  const terms = useTerms();
  const list = useHomeworkList(initial);
  const selection = useSelection();
  const { panel, setPanel, shown, closePanel } = useRecordPanel<"new">(null);

  const { assignments, total, query } = list;
  const columns = useHomeworkColumns(canEdit, list.patch);
  const picked = selection.of(assignments.map((item) => item.id));
  const empty =
    total === 0 && query.q === "" && query.due === "" && query.classId === "" && !list.loading;

  const removal = useListRemoval({
    remove: async (ids) => {
      await Promise.all(ids.map((one) => deleteHomework(one)));
    },
    onRemoved: (ids) => {
      list.remove(ids);
      selection.remove(ids);
    },
    success: (count) => (count === 1 ? "Assignment deleted" : `${count} assignments deleted`),
  });
  const deleteTarget = assignments.find((item) => item.id === removal.asking?.[0]);

  return (
    <RecordListLayout
      actions={
        canEdit ? (
          <NewRecordButton label="New assignment" onClick={() => setPanel("new")} />
        ) : undefined
      }
      empty={
        empty ? (
          <EmptyList
            mascot="postbot"
            title="No assignments yet"
            description={
              canEdit
                ? `Set work for a ${lower(terms.group.one)} in one ${lower(terms.subject.one)}, then record what each learner hands in and what you send back.`
                : "Assignments appear here once they are set."
            }
            actions={[canEdit && { label: "Set the work", onClick: () => setPanel("new") }]}
          />
        ) : undefined
      }
      lead={
        <StatStrip
          stats={[
            { label: "Still to come", value: counts.open.toLocaleString("en-US") },
            {
              label: "Learners who owe work",
              value: counts.missing.toLocaleString("en-US"),
              hint: "Past the day it was due",
            },
            {
              label: "Handed in late",
              value: counts.late.toLocaleString("en-US"),
              hint: "After the day it was due",
            },
          ]}
        />
      }
      viewBar={{
        "aria-label": "Assignments view",
        start: <ViewName name="All assignments" count={total.toLocaleString("en-US")} />,
        end: <HomeworkFilters list={list} classes={classes} subjects={subjects} />,
        details:
          query.due !== "" || query.classId !== "" || query.subjectId !== "" ? (
            <HomeworkFilterChips list={list} classes={classes} subjects={subjects} />
          ) : undefined,
      }}
      selection={{
        count: picked.chosen.length,
        label: "Selected assignments",
        onDelete: canDelete ? () => removal.ask(picked.chosen) : undefined,
        onClear: selection.clear,
      }}
      panel={{
        open: panel !== null,
        label: "New assignment",
        content:
          shown === "new" ? (
            <NewHomeworkPanel
              classes={classes}
              subjects={subjects}
              initialClassId={query.classId || undefined}
              onClose={closePanel}
              onCreated={(created) => {
                void list.reload();
                router.push(`/homework/${created.id}`);
              }}
            />
          ) : null,
      }}
      confirm={removal.dialog(
        removal.asking?.length === 1 ? "Delete assignment" : "Delete assignments",
        removal.asking?.length === 1
          ? `"${deleteTarget?.title ?? "This assignment"}" will be deleted, with every mark recorded for it.`
          : `${removal.asking?.length ?? 0} assignments will be deleted, with every mark recorded for them.`,
      )}
    >
      {assignments.length === 0 && !list.loading ? (
        <ListFallback
          error={list.error}
          noMatch={
            query.q === "" && query.classId === "" && query.subjectId === ""
              ? "No assignments are due on these terms yet."
              : "No assignments match this search."
          }
        />
      ) : (
        <DataGrid
          label="Assignments"
          storageKey="homework"
          columns={columns}
          rows={assignments}
          rowName={(item) => `${item.title}, ${item.class.name}`}
          selection={canDelete ? picked : undefined}
          selectLabel="Select all assignments"
          onOpen={(id) => router.push(`/homework/${id}`)}
          total={total}
          noun={total === 1 ? "assignment" : "assignments"}
          hasMore={assignments.length < total}
          pending={list.loading}
          onEndReached={list.loadMore}
          onAdd={canEdit ? () => setPanel("new") : undefined}
        />
      )}
    </RecordListLayout>
  );
}
