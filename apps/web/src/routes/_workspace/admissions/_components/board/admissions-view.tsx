import { useMemo } from "react";
import { useRouter } from "@/lib/nav";

import { IconBoard, IconFilter, IconLayoutList, ViewBarPicker } from "@repo/ui";

import { sortOptions } from "@/routes/_components/data-grid/grid-types";
import { DataGrid } from "@/routes/_components/data-grid/data-grid";
import { SortPicker } from "@/routes/_components/data-grid/view/sort-picker";
import { EmptyList } from "@/routes/_components/lists/states/empty-list";
import { BulkImportMenu } from "@/routes/_components/import/bulk-import-menu";
import { BulkImportPanel } from "@/routes/_components/import/bulk-import-panel";
import { ListFallback } from "@/routes/_components/lists/states/list-message";
import {
  NewRecordButton,
  RecordListLayout,
  ViewName,
} from "@/routes/_components/records/layout/record-list-layout";
import { useListRemoval } from "@/routes/_components/lists/managed/use-list-removal";
import {
  ClassChip,
  ClassFilterButton,
  FilterChip,
  RecordSearch,
} from "@/routes/_components/lists/controls/view-filters";
import { lower } from "@/lib/institution/terms";
import { useRecordPanel, useSelection } from "@/lib/lists/record-list";
import { choiceOf, useStoredChoice } from "@/lib/browser/stored-choice";
import { useTerms } from "@/lib/institution/terms-context";
import { deleteApplicants } from "../../_lib/admissions-api";
import { STAGES, STAGE_LABELS } from "../../_lib/format";
import { type Applicant, type ApplicantStage, type StageCounts } from "../../_lib/types";
import { useApplicantBoard } from "../../_lib/use-applicant-board";
import { useApplicantList } from "../../_lib/use-applicant-list";
import { AdmissionsBoard } from "./admissions-board";
import { ApplicantPanel } from "../applicant/applicant-panel";
import { useApplicantColumns } from "./applicant-columns";
import { NewApplicantPanel } from "./new-applicant-panel";
import type { SchoolClass } from "@/lib/directory/classes";
import type { Member } from "@/lib/directory/members";
import { fullName } from "@/routes/_components/data-grid/columns/person-name";

type Panel = { kind: "record"; id: string } | { kind: "new" } | { kind: "import" };

const words = (list: string) => (list === "" ? [] : list.split(","));

const VIEWS = ["board", "table"] as const;
const VIEW_LABELS = { board: "Board", table: "Table" } as const;

export function AdmissionsView({
  initial,
  classes,
  members,
  canEdit,
  canDelete,
  canEnroll,
  initialOpenId,
}: {
  initial: { applicants: Applicant[]; total: number; counts: StageCounts };
  classes: SchoolClass[];
  members: Member[];
  canEdit: boolean;
  canDelete: boolean;
  canEnroll: boolean;
  initialOpenId?: string;
}) {
  const terms = useTerms();
  const router = useRouter();
  const list = useApplicantList(initial);
  const [view, setView] = useStoredChoice("slatepencil-admissions-view", VIEWS, "board");
  const board = useApplicantBoard({
    active: view === "board",
    q: list.query.q,
    classId: list.query.classId,
  });
  const selection = useSelection();
  const { panel, setPanel, shown, closePanel } = useRecordPanel<Panel>(
    initialOpenId ? { kind: "record", id: initialOpenId } : null,
  );

  const { applicants, total, query, counts } = list;
  // A change on the record may move the applicant to another stage, so the counts are asked for again.
  const columns = useApplicantColumns(canEdit, (changed) => {
    list.patch(changed);
    void list.reload();
  });
  const sorts = useMemo(
    () => [...sortOptions(columns), { id: "recent", label: "Recently added" }],
    [columns],
  );
  const filtered = query.q !== "" || query.stage !== "" || query.classId !== "";
  const picked = selection.of(applicants.map((item) => item.id));
  const empty = total === 0 && !filtered && !list.loading;
  const ticked = words(query.stage);
  const classFilterLabel = classes.find((item) => item.id === query.classId)?.name ?? "";

  const removal = useListRemoval({
    remove: deleteApplicants,
    onRemoved: (ids) => {
      list.remove(ids);
      board.removed(ids);
      selection.remove(ids);
      if (panel?.kind === "record" && ids.includes(panel.id)) setPanel(null);
      void list.reload();
    },
    success: (count) => (count === 1 ? "Applicant deleted" : `${count} applicants deleted`),
  });
  const deleteTarget = applicants.find((item) => item.id === removal.asking?.[0]);

  return (
    <RecordListLayout
      actions={
        canEdit ? (
          <NewRecordButton label="New enquiry" onClick={() => setPanel({ kind: "new" })} />
        ) : undefined
      }
      empty={
        empty ? (
          <EmptyList
            mascot="deer"
            title="No enquiries yet"
            description={
              canEdit
                ? `Record each family that asks for a place, then follow them from enquiry to ${lower(terms.person.one)}.`
                : "Enquiries appear here once they are recorded."
            }
            actions={[
              canEdit && {
                label: "Import from a spreadsheet",
                onClick: () => setPanel({ kind: "import" }),
              },
              canEdit && { label: "Record an enquiry", onClick: () => setPanel({ kind: "new" }) },
            ]}
          />
        ) : undefined
      }
      viewBar={{
        "aria-label": `${terms.admissions} view`,
        start: (
          <ViewName
            name={`All ${terms.admissions.toLowerCase()}`}
            count={total.toLocaleString("en-US")}
          />
        ),
        end: (
          <>
            <RecordSearch
              label="Search applicants"
              value={list.searchText}
              onChange={list.setSearchText}
            />
            <ViewBarPicker
              label={VIEW_LABELS[view]}
              title="View"
              icon={
                view === "board" ? (
                  <IconBoard size="var(--t-icon-size-md)" />
                ) : (
                  <IconLayoutList size="var(--t-icon-size-md)" />
                )
              }
              options={VIEWS.map((id) => ({ id, label: VIEW_LABELS[id] }))}
              value={view}
              onValueChange={(next) => setView(choiceOf(next, VIEWS, view))}
            />
            {view === "table" ? (
              <ViewBarPicker
                multiple
                label="Stage"
                title="Stage"
                icon={<IconFilter size="var(--t-icon-size-md)" />}
                options={STAGES.map((id) => ({
                  id,
                  label: `${STAGE_LABELS[id]} (${counts[id] ?? 0})`,
                }))}
                value={ticked}
                active={ticked.length > 0}
                onValueChange={(next) => list.setFilter("stage", next.join(","))}
              />
            ) : null}
            <ClassFilterButton classes={classes} {...list.bind("classId")} />
            {view === "table" ? (
              <SortPicker options={sorts} defaultValue="name" {...list.bind("sort")} />
            ) : null}
            <BulkImportMenu
              kind="enquiries"
              onImport={canEdit ? () => setPanel({ kind: "import" }) : undefined}
            />
          </>
        ),
        details:
          (view === "table" && query.stage !== "") || query.classId !== "" ? (
            <>
              {view === "table" && query.stage !== "" ? (
                <FilterChip
                  name="Stage"
                  label={ticked.map((id) => STAGE_LABELS[id as ApplicantStage]).join(", ")}
                  onClear={() => list.setFilter("stage", "")}
                />
              ) : null}
              {query.classId !== "" ? (
                <ClassChip label={classFilterLabel} onClear={() => list.setFilter("classId", "")} />
              ) : null}
            </>
          ) : undefined,
      }}
      selection={{
        count: picked.chosen.length,
        label: "Selected applicants",
        onDelete: canDelete ? () => removal.ask(picked.chosen) : undefined,
        onClear: selection.clear,
      }}
      panel={{
        open: panel !== null,
        label:
          shown?.kind === "import"
            ? "Import enquiries"
            : shown?.kind === "new"
              ? "New enquiry"
              : "Applicant",
        content:
          shown?.kind === "import" ? (
            <BulkImportPanel
              kind="enquiries"
              onImported={() => {
                void list.reload();
                if (view === "board") board.reload();
                router.refresh();
              }}
              onClose={closePanel}
            />
          ) : shown?.kind === "new" ? (
            <NewApplicantPanel
              classes={classes}
              onClose={closePanel}
              onCreated={(created) => {
                void list.reload();
                if (view === "board") board.reload();
                router.refresh();
                setPanel({ kind: "record", id: created.id });
              }}
            />
          ) : shown?.kind === "record" ? (
            <ApplicantPanel
              key={shown.id}
              applicantId={shown.id}
              classes={classes}
              members={members}
              canEdit={canEdit}
              canDelete={canDelete}
              canEnroll={canEnroll}
              onChanged={(changed) => {
                list.patch(changed);
                void list.reload();
                board.changed(changed);
              }}
              onDelete={() => removal.ask([shown.id])}
              onClose={closePanel}
            />
          ) : null,
      }}
      confirm={removal.dialog(
        removal.asking?.length === 1 ? "Delete applicant" : "Delete applicants",
        removal.asking?.length === 1
          ? `${deleteTarget ? fullName(deleteTarget) : "This applicant"} will be deleted, with their papers, notes, tasks, files and meetings. A ${lower(terms.person.one)} they became is not deleted.`
          : `${removal.asking?.length ?? 0} applicants will be deleted, with their papers, notes, tasks, files and meetings. Any ${lower(terms.person.many)} they became are not deleted.`,
      )}
    >
      {view === "board" ? (
        <AdmissionsBoard
          board={board}
          canEdit={canEdit}
          canEnroll={canEnroll}
          onOpen={(id) => setPanel({ kind: "record", id })}
          onNew={() => setPanel({ kind: "new" })}
          onEnrolled={(studentId) => router.push(`/students/${studentId}`)}
        />
      ) : applicants.length === 0 && !list.loading ? (
        <ListFallback error={list.error} noMatch="No applicants match this search." />
      ) : (
        <DataGrid
          label={terms.admissions}
          storageKey="admissions"
          columns={columns}
          rows={applicants}
          rowName={fullName}
          selection={canDelete ? picked : undefined}
          selectLabel="Select all applicants"
          openId={panel?.kind === "record" ? panel.id : null}
          onOpen={(id) => setPanel({ kind: "record", id })}
          sort={query.sort}
          defaultSort="name"
          onSortChange={(sort) => list.setFilter("sort", sort)}
          total={total}
          noun="applicants"
          hasMore={applicants.length < total}
          pending={list.loading}
          onEndReached={list.loadMore}
          onAdd={canEdit ? () => setPanel({ kind: "new" }) : undefined}
        />
      )}
    </RecordListLayout>
  );
}
