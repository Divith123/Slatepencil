import { IconFilter, ViewBarPicker } from "@repo/ui";

import { SortPicker } from "@/routes/_components/data-grid/view/sort-picker";
import {
  ClassChip,
  ClassFilterButton,
  FilterChip,
  RecordSearch,
} from "@/routes/_components/lists/controls/view-filters";
import { lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";
import { STATUSES, STATUS_LABELS } from "../_lib/format";
import type { ExamStatus, ExamYear } from "../_lib/types";
import type { useExamList } from "../_lib/use-exam-list";
import type { SchoolClass } from "@/lib/directory/classes";

type List = ReturnType<typeof useExamList>;

/** The controls in the view bar over the exams: search, then narrow by results and group, then sort. */
export function ExamFilters({
  list,
  classes,
  years,
  sorts,
}: {
  list: List;
  classes: SchoolClass[];
  years: readonly ExamYear[];
  sorts: { id: string; label: string }[];
}) {
  const terms = useTerms();

  return (
    <>
      <RecordSearch
        label={`Search ${lower(terms.exam.many)}`}
        value={list.searchText}
        onChange={list.setSearchText}
      />
      {years.length > 0 ? (
        <ViewBarPicker
          label={terms.academicYear.one}
          title={terms.academicYear.one}
          icon={<IconFilter size="var(--t-icon-size-md)" />}
          options={[
            { id: "", label: `All ${lower(terms.academicYear.many)}` },
            ...years.map((year) => ({ id: year.id, label: year.name })),
          ]}
          value={list.query.yearId}
          active={list.query.yearId !== ""}
          onValueChange={(next) => list.setFilter("yearId", next)}
        />
      ) : null}
      <ViewBarPicker
        label="Results"
        title="Results"
        icon={<IconFilter size="var(--t-icon-size-md)" />}
        options={[
          { id: "", label: "Any" },
          ...STATUSES.map((id) => ({ id, label: STATUS_LABELS[id] })),
        ]}
        value={list.query.status}
        active={list.query.status !== ""}
        onValueChange={(next) => list.setFilter("status", next)}
      />
      <ClassFilterButton classes={classes} {...list.bind("classId")} />
      <SortPicker options={sorts} defaultValue="class" {...list.bind("sort")} />
    </>
  );
}

/** The filters in force, as chips that take each one off. */
export function ExamFilterChips({
  list,
  classes,
  years,
}: {
  list: List;
  classes: SchoolClass[];
  years: readonly ExamYear[];
}) {
  const terms = useTerms();
  const { status, classId, yearId } = list.query;

  return (
    <>
      {yearId !== "" ? (
        <FilterChip
          name={terms.academicYear.one}
          label={years.find((year) => year.id === yearId)?.name ?? ""}
          onClear={() => list.setFilter("yearId", "")}
        />
      ) : null}
      {status !== "" ? (
        <FilterChip
          name="Results"
          label={STATUS_LABELS[status as ExamStatus] ?? status}
          onClear={() => list.setFilter("status", "")}
        />
      ) : null}
      {classId !== "" ? (
        <ClassChip
          label={classes.find((item) => item.id === classId)?.name ?? ""}
          onClear={() => list.setFilter("classId", "")}
        />
      ) : null}
    </>
  );
}
