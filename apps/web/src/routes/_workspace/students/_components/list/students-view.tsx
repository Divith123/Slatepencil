import { useMemo } from "react";
import { useRouter } from "@/lib/nav";

import { ListFallback } from "@/routes/_components/lists/states/list-message";
import { DataGrid } from "@/routes/_components/data-grid/data-grid";
import { useListRemoval } from "@/routes/_components/lists/managed/use-list-removal";
import { EmptyList } from "@/routes/_components/lists/states/empty-list";
import {
  NewRecordButton,
  RecordListLayout,
} from "@/routes/_components/records/layout/record-list-layout";
import {
  ClassChip,
  ClassFilterButton,
  PeopleName,
  PeopleSearch,
} from "@/routes/_components/lists/controls/view-filters";
import { useRecordPanel, useSelection } from "@/lib/lists/record-list";
import { BulkImportPanel } from "@/routes/_components/import/bulk-import-panel";
import { ImportOptionsButton } from "@/routes/_components/import/import-options-button";
import { downloadSheet } from "@/routes/_components/import/sheets/spreadsheet";
import { templateRows } from "../../_lib/import/template";
import { deleteStudents } from "../../_lib/students-api";
import { useStudentList } from "../../_lib/use-student-list";
import { ImportPanel } from "./import-panel";
import { NewStudentPanel } from "./new-student-panel";
import { StudentPanel } from "../record/student-panel";
import { StudentScopeButton, StudentScopeChip } from "./student-scope";
import { useStudentColumns } from "./students-columns";
import { SortPicker } from "@/routes/_components/data-grid/view/sort-picker";
import { sortOptions } from "@/routes/_components/data-grid/grid-types";
import { useTerms } from "@/lib/institution/terms-context";
import { lower } from "@/lib/institution/terms";
import type { SchoolClass } from "@/lib/directory/classes";
import type { StudentSummary } from "@/lib/directory/students";
import { fullName } from "@/routes/_components/data-grid/columns/person-name";

type Panel =
  { kind: "record"; id: string } | { kind: "new" } | { kind: "import" } | { kind: "guardians" };

export function StudentsView({
  initial,
  classes,
  canEdit,
  canDelete,
  initialOpenId,
  initialImport,
}: {
  initial: { students: StudentSummary[]; total: number };
  classes: SchoolClass[];
  canEdit: boolean;
  canDelete: boolean;
  initialOpenId?: string;
  initialImport: boolean;
}) {
  const terms = useTerms();
  const router = useRouter();
  const list = useStudentList(initial);
  const selection = useSelection();

  const { panel, setPanel, shown, closePanel } = useRecordPanel<Panel>(
    initialImport && canEdit
      ? { kind: "import" }
      : initialOpenId
        ? { kind: "record", id: initialOpenId }
        : null,
  );
  const { students, total, query } = list;
  const columns = useStudentColumns(classes, canEdit, list.patch);
  const sorts = useMemo(
    () => [...sortOptions(columns), { id: "recent", label: "Recently added" }],
    [columns],
  );
  const filtered = query.q !== "" || query.classId !== "" || query.status !== "";
  const visibleIds = students.map((student) => student.id);
  const picked = selection.of(visibleIds);
  const selectedVisible = picked.chosen;
  const classFilterLabel =
    query.classId === "none"
      ? `No ${lower(terms.group.one)}`
      : (classes.find((item) => item.id === query.classId)?.name ?? "");
  const empty = total === 0 && !filtered && !list.loading;

  const removal = useListRemoval({
    remove: deleteStudents,
    onRemoved: (ids) => {
      list.remove(ids);
      selection.remove(ids);
      if (panel?.kind === "record" && ids.includes(panel.id)) setPanel(null);
    },
    success: (count) =>
      count === 1 ? `${terms.person.one} deleted` : `${count} ${lower(terms.person.many)} deleted`,
  });

  const deleteTarget = students.find((student) => student.id === removal.asking?.[0]);

  return (
    <RecordListLayout
      actions={
        canEdit ? (
          <NewRecordButton
            label={`New ${lower(terms.person.one)}`}
            onClick={() => setPanel({ kind: "new" })}
          />
        ) : undefined
      }
      empty={
        empty ? (
          <EmptyList
            mascot="cap"
            title={`No ${lower(terms.person.many)} yet`}
            description={
              canEdit
                ? "Import a spreadsheet, or add them one by one."
                : `${terms.person.many} appear here once they are added.`
            }
            actions={[
              canEdit && {
                label: "Import from a spreadsheet",
                onClick: () => setPanel({ kind: "import" }),
              },
              canEdit && { label: "Add one", onClick: () => setPanel({ kind: "new" }) },
            ]}
          />
        ) : undefined
      }
      viewBar={{
        "aria-label": `${terms.person.many} view`,
        start: <PeopleName total={total} />,
        end: (
          <>
            <PeopleSearch value={list.searchText} onChange={list.setSearchText} />
            <ClassFilterButton classes={classes} {...list.bind("classId")} />
            <StudentScopeButton {...list.bind("status")} />
            <SortPicker options={sorts} defaultValue="name" {...list.bind("sort")} />
            <ImportOptionsButton
              many={lower(terms.person.many)}
              onImport={canEdit ? () => setPanel({ kind: "import" }) : undefined}
              more={
                canEdit
                  ? [
                      {
                        id: "guardians",
                        label: `Import more ${lower(terms.guardian.many)}…`,
                        onSelect: () => setPanel({ kind: "guardians" }),
                      },
                    ]
                  : []
              }
              onTemplate={(format) =>
                void downloadSheet(format, "students-template", templateRows(terms))
              }
            />
          </>
        ),
        details:
          query.classId !== "" || query.status !== "" ? (
            <>
              {query.classId !== "" ? (
                <ClassChip label={classFilterLabel} onClear={() => list.setFilter("classId", "")} />
              ) : null}
              {query.status !== "" ? (
                <StudentScopeChip onClear={() => list.setFilter("status", "")} />
              ) : null}
            </>
          ) : undefined,
      }}
      selection={{
        count: selectedVisible.length,
        label: `Selected ${lower(terms.person.many)}`,
        onDelete: canDelete ? () => removal.ask(selectedVisible) : undefined,
        onClear: selection.clear,
      }}
      panel={{
        open: panel !== null,
        label:
          shown?.kind === "import"
            ? `Import ${lower(terms.person.many)}`
            : shown?.kind === "guardians"
              ? `Import ${lower(terms.guardian.many)}`
              : shown?.kind === "new"
                ? `New ${lower(terms.person.one)}`
                : terms.person.one,
        content:
          shown?.kind === "guardians" ? (
            <BulkImportPanel
              kind="guardians"
              onImported={() => void list.reload()}
              onClose={closePanel}
            />
          ) : shown?.kind === "import" ? (
            <ImportPanel
              hasClasses={classes.length > 0}
              onImported={() => {
                void list.reload();
                router.refresh();
              }}
              onClose={closePanel}
            />
          ) : shown?.kind === "new" ? (
            <NewStudentPanel
              classes={classes}
              onClose={closePanel}
              onCreated={(created) => {
                void list.reload();
                router.refresh();
                setPanel({ kind: "record", id: created.id });
              }}
            />
          ) : shown?.kind === "record" ? (
            <StudentPanel
              key={shown.id}
              studentId={shown.id}
              classes={classes}
              canEdit={canEdit}
              canDelete={canDelete}
              onChanged={list.patch}
              onDelete={() => removal.ask([shown.id])}
              onClose={closePanel}
            />
          ) : null,
      }}
      confirm={removal.dialog(
        removal.asking?.length === 1
          ? `Delete ${lower(terms.person.one)}`
          : `Delete ${lower(terms.person.many)}`,
        removal.asking?.length === 1
          ? `${deleteTarget ? fullName(deleteTarget) : `This ${lower(terms.person.one)}`} and their ${lower(terms.guardian.many)} will be deleted.`
          : `${removal.asking?.length ?? 0} ${lower(terms.person.many)} and their ${lower(terms.guardian.many)} will be deleted.`,
      )}
    >
      {students.length === 0 && !list.loading ? (
        <ListFallback
          error={list.error}
          noMatch={`No ${lower(terms.person.many)} match this search.`}
        />
      ) : (
        <DataGrid
          label={terms.person.many}
          storageKey="students"
          columns={columns}
          rows={students}
          rowName={fullName}
          selection={picked}
          selectLabel={`Select all ${lower(terms.person.many)}`}
          openId={panel?.kind === "record" ? panel.id : null}
          onOpen={(id) => setPanel({ kind: "record", id })}
          sort={list.filters.sort}
          defaultSort="name"
          onSortChange={(sort) => list.setFilter("sort", sort)}
          total={total}
          noun={lower(terms.person.many)}
          hasMore={students.length < total}
          pending={list.loading}
          onEndReached={list.loadMore}
          onAdd={canEdit ? () => setPanel({ kind: "new" }) : undefined}
        />
      )}
    </RecordListLayout>
  );
}
