import { useMemo } from "react";
import { useRouter } from "@/lib/nav";

import { IconFilter, ViewBarPicker } from "@repo/ui";

import { sortOptions } from "@/routes/_components/data-grid/grid-types";
import { DataGrid } from "@/routes/_components/data-grid/data-grid";
import { SortPicker } from "@/routes/_components/data-grid/view/sort-picker";
import { EmptyList } from "@/routes/_components/lists/states/empty-list";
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
import { useRecordPanel, useSelection } from "@/lib/lists/record-list";
import { lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";
import { deleteApplicants } from "../../admissions/_lib/admissions-api";
import { SOURCE_LABELS, SOURCES, STAGES, STAGE_LABELS } from "../../admissions/_lib/format";
import { type ApplicantStage, type StageCounts } from "../../admissions/_lib/types";
import { ApplicantPanel } from "../../admissions/_components/applicant/applicant-panel";
import { NewApplicantPanel } from "../../admissions/_components/board/new-applicant-panel";
import { LeadActions } from "./lead-actions";
import { useLeadColumns } from "./leads-columns";
import { useLeadList } from "../_lib/use-lead-list";
import type { Lead } from "../_lib/types";
import type { SchoolClass } from "@/lib/directory/classes";
import type { Member } from "@/lib/directory/members";
import { fullName } from "@/routes/_components/data-grid/columns/person-name";

type Panel = { kind: "record"; id: string } | { kind: "new" };

const words = (list: string) => (list === "" ? [] : list.split(","));

/** The owner queues the picker offers: everyone's, mine, nobody's, then each member by name. */
const ownerOptions = (members: readonly Member[]) => [
  { id: "all", label: "Everyone's leads" },
  { id: "mine", label: "Mine" },
  { id: "unassigned", label: "Unassigned" },
  ...members.map((member) => ({ id: member.id, label: member.name })),
];

const FOLLOW_UPS = [
  { id: "any", label: "Any follow-up" },
  { id: "true", label: "Late only" },
] as const;

export function LeadsView({
  initial,
  classes,
  members,
  canEdit,
  canDelete,
  canEnroll,
  initialOpenId,
}: {
  initial: { leads: Lead[]; total: number; counts: StageCounts };
  classes: SchoolClass[];
  members: Member[];
  canEdit: boolean;
  canDelete: boolean;
  canEnroll: boolean;
  initialOpenId?: string;
}) {
  const terms = useTerms();
  const router = useRouter();
  const label = terms.leads;
  const list = useLeadList(initial);
  const selection = useSelection();
  const { panel, setPanel, shown, closePanel } = useRecordPanel<Panel>(
    initialOpenId ? { kind: "record", id: initialOpenId } : null,
  );

  const { leads, total, query, counts } = list;
  // A change on the record may move the lead to another stage, so the counts are asked for again.
  const columns = useLeadColumns(canEdit, members, (changed) => {
    list.patch(changed);
    void list.reload();
  });
  const sorts = useMemo(() => sortOptions(columns), [columns]);

  const ticked = words(query.stage);
  const sources = words(query.source);
  const ownerLabel = ownerOptions(members).find((option) => option.id === query.owner)?.label ?? "";
  const classFilterLabel = classes.find((item) => item.id === query.classId)?.name ?? "";
  const stageDefault = query.stage === "enquiry";
  const filtered =
    query.q !== "" ||
    !stageDefault ||
    query.classId !== "" ||
    query.owner !== "" ||
    query.source !== "" ||
    query.overdue === "true";
  const picked = selection.of(leads.map((item) => item.id));
  const empty = total === 0 && !filtered && !list.loading;

  const removal = useListRemoval({
    remove: deleteApplicants,
    onRemoved: (ids) => {
      list.remove(ids);
      selection.remove(ids);
      if (panel?.kind === "record" && ids.includes(panel.id)) setPanel(null);
      void list.reload();
    },
    success: (count) => (count === 1 ? "Lead deleted" : `${count} leads deleted`),
  });
  const deleteTarget = leads.find((item) => item.id === removal.asking?.[0]);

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
            mascot="postbot"
            title="No enquiries yet"
            description={
              canEdit
                ? "Record each family that asks for a place, then chase them from here until they apply."
                : "Enquiries appear here once they are recorded."
            }
            actions={
              canEdit
                ? [{ label: "Record an enquiry", onClick: () => setPanel({ kind: "new" }) }]
                : undefined
            }
          />
        ) : undefined
      }
      viewBar={{
        "aria-label": `${label} view`,
        start: <ViewName name={label} count={total.toLocaleString("en-US")} />,
        end: (
          <>
            <RecordSearch
              label="Search leads"
              value={list.searchText}
              onChange={list.setSearchText}
            />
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
            <ViewBarPicker
              label="Owner"
              title="Owner"
              icon={<IconFilter size="var(--t-icon-size-md)" />}
              options={ownerOptions(members)}
              value={query.owner === "" ? "all" : query.owner}
              active={query.owner !== ""}
              onValueChange={(next) => list.setFilter("owner", next === "all" ? "" : next)}
            />
            <ViewBarPicker
              multiple
              label="Source"
              title="Source"
              icon={<IconFilter size="var(--t-icon-size-md)" />}
              options={SOURCES.map((id) => ({ id, label: SOURCE_LABELS[id] }))}
              value={sources}
              active={sources.length > 0}
              onValueChange={(next) => list.setFilter("source", next.join(","))}
            />
            <ViewBarPicker
              label="Follow-up"
              title="Follow-up"
              icon={<IconFilter size="var(--t-icon-size-md)" />}
              options={[...FOLLOW_UPS]}
              value={query.overdue === "true" ? "true" : "any"}
              active={query.overdue === "true"}
              onValueChange={(next) => list.setFilter("overdue", next === "true" ? "true" : "")}
            />
            <ClassFilterButton classes={classes} {...list.bind("classId")} />
            <SortPicker options={sorts} defaultValue="-enquired" {...list.bind("sort")} />
          </>
        ),
        details:
          !stageDefault ||
          query.owner !== "" ||
          query.source !== "" ||
          query.overdue === "true" ||
          query.classId !== "" ? (
            <>
              {!stageDefault ? (
                <FilterChip
                  name="Stage"
                  label={
                    ticked.length > 0
                      ? ticked.map((id) => STAGE_LABELS[id as ApplicantStage]).join(", ")
                      : "All stages"
                  }
                  onClear={() => list.setFilter("stage", "enquiry")}
                />
              ) : null}
              {query.owner !== "" ? (
                <FilterChip
                  name="Owner"
                  label={ownerLabel}
                  onClear={() => list.setFilter("owner", "")}
                />
              ) : null}
              {query.source !== "" ? (
                <FilterChip
                  name="Source"
                  label={sources
                    .map((id) => SOURCE_LABELS[id as keyof typeof SOURCE_LABELS])
                    .join(", ")}
                  onClear={() => list.setFilter("source", "")}
                />
              ) : null}
              {query.overdue === "true" ? (
                <FilterChip
                  name="Follow-up"
                  label="Late only"
                  onClear={() => list.setFilter("overdue", "")}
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
        label: "Selected leads",
        onDelete: canDelete ? () => removal.ask(picked.chosen) : undefined,
        onClear: selection.clear,
      }}
      panel={{
        open: panel !== null,
        label: shown?.kind === "new" ? "New enquiry" : "Applicant",
        content:
          shown?.kind === "new" ? (
            <NewApplicantPanel
              classes={classes}
              onClose={closePanel}
              onCreated={(created) => {
                void list.reload();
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
              footerExtras={<LeadActions />}
              onChanged={(changed) => {
                const previous = leads.find((item) => item.id === changed.id);
                list.patch({ ...changed, nextAction: previous?.nextAction ?? null });
                void list.reload();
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
      {leads.length === 0 && !list.loading ? (
        <ListFallback error={list.error} noMatch="No leads match this search." />
      ) : (
        <DataGrid
          label={label}
          storageKey="admission-leads"
          columns={columns}
          rows={leads}
          rowName={fullName}
          selection={canDelete ? picked : undefined}
          selectLabel="Select all leads"
          openId={panel?.kind === "record" ? panel.id : null}
          onOpen={(id) => setPanel({ kind: "record", id })}
          sort={query.sort}
          defaultSort="-enquired"
          onSortChange={(sort) => list.setFilter("sort", sort)}
          total={total}
          noun="leads"
          hasMore={leads.length < total}
          pending={list.loading}
          onEndReached={list.loadMore}
          onAdd={canEdit ? () => setPanel({ kind: "new" }) : undefined}
        />
      )}
    </RecordListLayout>
  );
}
