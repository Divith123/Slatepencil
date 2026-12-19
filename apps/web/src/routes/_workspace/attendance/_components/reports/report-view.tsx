import { ListFallback } from "@/routes/_components/lists/states/list-message";
import { EmptyList } from "@/routes/_components/lists/states/empty-list";
import { RecordListLayout } from "@/routes/_components/records/layout/record-list-layout";
import {
  ClassChip,
  ClassFilterButton,
  FilterChip,
  PeopleName,
  PeopleSearch,
  PeriodButton,
} from "@/routes/_components/lists/controls/view-filters";
import { lower } from "@/lib/institution/terms";
import { usePagedList } from "@/lib/lists/paged-list";
import { PERIOD_LABELS, periodRange, type PeriodId } from "@/lib/time/periods";
import { useRecordPanel } from "@/lib/lists/record-list";
import { useTerms } from "@/lib/institution/terms-context";
import { fetchReport } from "../../_lib/attendance-api";
import type { ReportRow, ReportSort } from "../../_lib/types";
import { LEVEL_LABELS, LevelButton, ReportSortButton } from "./report-controls";
import { ReportTable } from "./report-table";
import { StudentAttendancePanel } from "./student-attendance-panel";
import type { SchoolClass } from "@/lib/directory/classes";

const DEFAULT_FILTERS: {
  classId: string;
  below: string;
  sort: ReportSort;
  period: PeriodId;
  from: string;
  to: string;
} = { classId: "", below: "", sort: "attendance", period: "month", from: "", to: "" };

export function ReportView({
  initial,
  classes,
}: {
  initial: { rows: ReportRow[]; total: number; from: string; to: string };
  classes: SchoolClass[];
}) {
  const terms = useTerms();
  const list = usePagedList({
    initial: {
      items: initial.rows,
      total: initial.total,
      meta: { from: initial.from, to: initial.to },
    },
    // The server picked this month; the first fetch after a change names the dates itself.
    defaultFilters: { ...DEFAULT_FILTERS, from: initial.from, to: initial.to },
    fetchPage: fetchReport,
    failure: "The report could not be loaded.",
  });
  const {
    panel: openId,
    setPanel: setOpenId,
    shown: shownId,
    closePanel,
  } = useRecordPanel<string>();

  const { items, total, query } = list;
  const period = list.meta ?? { from: initial.from, to: initial.to };
  const filtered = query.q !== "" || query.classId !== "" || query.below !== "";
  const empty = total === 0 && !filtered && !list.loading;
  const classLabel =
    query.classId === "none"
      ? `No ${lower(terms.group.one)}`
      : (classes.find((item) => item.id === query.classId)?.name ?? "");

  return (
    <RecordListLayout
      empty={
        empty ? (
          <EmptyList
            mascot="cap"
            title={`No ${lower(terms.person.many)} yet`}
            description={`The report lists every ${lower(terms.person.one)} once they are added.`}
          />
        ) : undefined
      }
      viewBar={{
        "aria-label": "Attendance report view",
        start: <PeopleName total={total} />,
        end: (
          <>
            <PeopleSearch value={list.searchText} onChange={list.setSearchText} />
            <PeriodButton
              value={list.filters.period}
              onChange={(next) =>
                list.setFilters((current) => ({
                  ...current,
                  period: next,
                  ...periodRange(next, initial.to),
                }))
              }
            />
            <ClassFilterButton
              classes={classes}
              value={list.filters.classId}
              onChange={(classId) => list.setFilter("classId", classId)}
            />
            <LevelButton
              value={list.filters.below}
              onChange={(below) => list.setFilter("below", below)}
            />
            <ReportSortButton
              value={list.filters.sort}
              onChange={(sort) => list.setFilter("sort", sort)}
            />
          </>
        ),
        details:
          query.period !== "month" || query.classId !== "" || query.below !== "" ? (
            <>
              {query.period !== "month" ? (
                <FilterChip
                  name="Date"
                  label={PERIOD_LABELS[query.period]}
                  onClear={() =>
                    list.setFilters((current) => ({
                      ...current,
                      period: "month",
                      ...periodRange("month", initial.to),
                    }))
                  }
                />
              ) : null}
              {query.classId !== "" ? (
                <ClassChip label={classLabel} onClear={() => list.setFilter("classId", "")} />
              ) : null}
              {query.below !== "" ? (
                <FilterChip
                  name="Attendance"
                  label={LEVEL_LABELS[query.below] ?? query.below}
                  onClear={() => list.setFilter("below", "")}
                />
              ) : null}
            </>
          ) : undefined,
      }}
      panel={{
        open: openId !== null,
        label: `${terms.person.one} attendance`,
        content: shownId ? (
          <StudentAttendancePanel
            key={shownId}
            studentId={shownId}
            from={period.from}
            to={period.to}
            onClose={closePanel}
          />
        ) : null,
      }}
    >
      {items.length === 0 && !list.loading ? (
        <ListFallback
          error={list.error}
          noMatch={`No ${lower(terms.person.many)} match this search.`}
        />
      ) : (
        <ReportTable
          rows={items}
          total={total}
          openId={openId}
          hasMore={items.length < total}
          pending={list.loading}
          onOpen={setOpenId}
          onEndReached={list.loadMore}
        />
      )}
    </RecordListLayout>
  );
}
