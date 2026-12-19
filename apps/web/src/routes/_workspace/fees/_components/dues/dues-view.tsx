import { useCallback, useState } from "react";

import { LightButton, useToast } from "@repo/ui";

import { BulkImportMenu } from "@/routes/_components/import/bulk-import-menu";
import { BulkImportPanel } from "@/routes/_components/import/bulk-import-panel";
import { ListFallback } from "@/routes/_components/lists/states/list-message";
import { EmptyList } from "@/routes/_components/lists/states/empty-list";
import { RecordListLayout } from "@/routes/_components/records/layout/record-list-layout";
import {
  ClassChip,
  ClassFilterButton,
  FilterChip,
  PeopleName,
  RecordSearch,
} from "@/routes/_components/lists/controls/view-filters";
import { counted, lower } from "@/lib/institution/terms";
import { usePagedList } from "@/lib/lists/paged-list";
import { useRecordPanel, useSelection } from "@/lib/lists/record-list";
import { useTerms } from "@/lib/institution/terms-context";
import { fetchDues, fetchSummary } from "../../_lib/fees-api";
import type { DueRow, DueSort, DueStatus, FeeSummary } from "../../_lib/types";
import { BulkChargePanel } from "./bulk-charge-panel";
import { DueSortButton, StatusFilterButton, statusLabels } from "./dues-controls";
import { DuesTable } from "./dues-table";
import { FeesSummary } from "./fees-summary";
import { StudentFeesPanel } from "../student/student-fees-panel";
import type { SchoolClass } from "@/lib/directory/classes";

type Panel =
  { kind: "student"; id: string } | { kind: "charge"; ids: string[] } | { kind: "import" };

const DEFAULT_FILTERS: { classId: string; status: DueStatus; sort: DueSort } = {
  classId: "",
  status: "",
  sort: "balance",
};

export function DuesView({
  initial,
  summary: initialSummary,
  classes,
  canEdit,
  canDelete,
  initialOpenId,
}: {
  initial: { dues: DueRow[]; total: number; currency: string };
  summary: FeeSummary | null;
  classes: SchoolClass[];
  canEdit: boolean;
  canDelete: boolean;
  initialOpenId?: string;
}) {
  const terms = useTerms();
  const { enqueueToast } = useToast();
  const list = usePagedList({
    initial: { items: initial.dues, total: initial.total },
    defaultFilters: DEFAULT_FILTERS,
    fetchPage: fetchDues,
    failure: "The dues could not be loaded.",
  });
  const selection = useSelection();
  const [summary, setSummary] = useState(initialSummary);
  const { panel, setPanel, shown, closePanel } = useRecordPanel<Panel>(
    initialOpenId ? { kind: "student", id: initialOpenId } : null,
  );

  const { items: rows, total, query } = list;
  const filtered = query.q !== "" || query.classId !== "" || query.status !== "";
  const visibleIds = rows.map((row) => row.id);
  const picked = selection.of(visibleIds);
  const selectedVisible = picked.chosen;
  const classLabel =
    query.classId === "none"
      ? `No ${lower(terms.group.one)}`
      : (classes.find((item) => item.id === query.classId)?.name ?? "");
  const empty = total === 0 && !filtered && !list.loading;
  const currency = initial.currency;

  /** Something changed in a panel: read the list and the totals again. */
  const refresh = useCallback(() => {
    void list.reload();
    fetchSummary()
      .then(setSummary)
      .catch(() => undefined);
  }, [list]);

  return (
    <RecordListLayout
      empty={
        empty ? (
          <EmptyList
            mascot="pirate"
            title="No fees charged yet"
            description={
              canEdit
                ? `Set what each ${lower(terms.group.one)} pays, then charge ${lower(terms.person.many)}. Dues show up here.`
                : `Dues appear here once ${lower(terms.person.many)} have been charged.`
            }
            actions={[
              canEdit && { label: "Set up fees", href: "/fees/structure" },
              canEdit && {
                label: "Import what families owe",
                onClick: () => setPanel({ kind: "import" }),
              },
            ]}
          />
        ) : undefined
      }
      lead={summary ? <FeesSummary summary={summary} /> : undefined}
      viewBar={{
        "aria-label": "Dues view",
        start: <PeopleName total={total} />,
        end: (
          <>
            <RecordSearch
              label="Search dues"
              value={list.searchText}
              onChange={list.setSearchText}
            />
            <ClassFilterButton
              classes={classes}
              value={list.filters.classId}
              onChange={(classId) => list.setFilter("classId", classId)}
            />
            <StatusFilterButton
              value={list.filters.status}
              onChange={(status) => list.setFilter("status", status)}
            />
            <DueSortButton
              value={list.filters.sort}
              onChange={(sort) => list.setFilter("sort", sort)}
            />
            <BulkImportMenu
              kind="dues"
              onImport={canEdit ? () => setPanel({ kind: "import" }) : undefined}
            />
          </>
        ),
        details:
          query.classId !== "" || query.status !== "" ? (
            <>
              {query.classId !== "" ? (
                <ClassChip label={classLabel} onClear={() => list.setFilter("classId", "")} />
              ) : null}
              {query.status !== "" ? (
                <FilterChip
                  name="Status"
                  label={statusLabels(terms.person.many)[query.status]}
                  onClear={() => list.setFilter("status", "")}
                />
              ) : null}
            </>
          ) : undefined,
      }}
      selection={{
        count: selectedVisible.length,
        label: `Selected ${lower(terms.person.many)}`,
        actions: canEdit ? (
          <LightButton onClick={() => setPanel({ kind: "charge", ids: selectedVisible })}>
            Add charge
          </LightButton>
        ) : undefined,
        onClear: selection.clear,
      }}
      panel={{
        open: panel !== null,
        label:
          shown?.kind === "import"
            ? "Import opening balances"
            : shown?.kind === "charge"
              ? "Add charge"
              : `${terms.person.one} fees`,
        content:
          shown?.kind === "import" ? (
            <BulkImportPanel kind="dues" onImported={refresh} onClose={closePanel} />
          ) : shown?.kind === "charge" ? (
            <BulkChargePanel
              studentIds={shown.ids}
              currency={currency}
              today={summary?.today ?? ""}
              onClose={closePanel}
              onCharged={(count) => {
                selection.clear();
                setPanel(null);
                refresh();
                enqueueToast({
                  variant: "success",
                  children: `${counted(count, terms.person)} charged`,
                  duration: 2000,
                });
              }}
            />
          ) : shown?.kind === "student" ? (
            <StudentFeesPanel
              key={shown.id}
              studentId={shown.id}
              canEdit={canEdit}
              canDelete={canDelete}
              onChanged={refresh}
              onClose={closePanel}
            />
          ) : null,
      }}
    >
      {rows.length === 0 && !list.loading ? (
        <ListFallback
          error={list.error}
          noMatch={`No ${lower(terms.person.many)} match this search.`}
        />
      ) : (
        <DuesTable
          rows={rows}
          total={total}
          currency={currency}
          selection={picked}
          openId={panel?.kind === "student" ? panel.id : null}
          hasMore={rows.length < total}
          pending={list.loading}
          onOpen={(id) => setPanel({ kind: "student", id })}
          onEndReached={list.loadMore}
        />
      )}
    </RecordListLayout>
  );
}
