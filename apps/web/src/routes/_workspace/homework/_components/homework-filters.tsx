import { IconFilter, ViewBarPicker } from "@repo/ui";

import {
  ClassChip,
  ClassFilterButton,
  FilterChip,
  RecordSearch,
} from "@/routes/_components/lists/controls/view-filters";
import { lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";
import type { SubjectChoice } from "../_lib/types";
import type { useHomeworkList } from "../_lib/use-homework-list";
import type { SchoolClass } from "@/lib/directory/classes";

type List = ReturnType<typeof useHomeworkList>;

const DUE_OPTIONS = [
  { id: "", label: "Any day" },
  { id: "upcoming", label: "Still to come" },
  { id: "past", label: "Past due" },
];

/** The controls in the view bar over the assignments: search, then narrow by day, group and subject. */
export function HomeworkFilters({
  list,
  classes,
  subjects,
}: {
  list: List;
  classes: SchoolClass[];
  subjects: readonly SubjectChoice[];
}) {
  const terms = useTerms();

  return (
    <>
      <RecordSearch
        label="Search assignments"
        value={list.searchText}
        onChange={list.setSearchText}
      />
      <ViewBarPicker
        label="Due"
        title="Due"
        icon={<IconFilter size="var(--t-icon-size-md)" />}
        options={DUE_OPTIONS}
        value={list.query.due}
        active={list.query.due !== ""}
        onValueChange={(next) => list.setFilter("due", next)}
      />
      <ClassFilterButton classes={classes} {...list.bind("classId")} />
      {subjects.length > 0 ? (
        <ViewBarPicker
          label={terms.subject.one}
          title={terms.subject.one}
          icon={<IconFilter size="var(--t-icon-size-md)" />}
          options={[
            { id: "", label: `All ${lower(terms.subject.many)}` },
            ...subjects.map((subject) => ({ id: subject.id, label: subject.name })),
          ]}
          value={list.query.subjectId}
          active={list.query.subjectId !== ""}
          onValueChange={(next) => list.setFilter("subjectId", next)}
        />
      ) : null}
    </>
  );
}

/** The filters in force, as chips that take each one off. */
export function HomeworkFilterChips({
  list,
  classes,
  subjects,
}: {
  list: List;
  classes: SchoolClass[];
  subjects: readonly SubjectChoice[];
}) {
  const terms = useTerms();
  const { due, classId, subjectId } = list.query;

  return (
    <>
      {due !== "" ? (
        <FilterChip
          name="Due"
          label={DUE_OPTIONS.find((option) => option.id === due)?.label ?? ""}
          onClear={() => list.setFilter("due", "")}
        />
      ) : null}
      {classId !== "" ? (
        <ClassChip
          label={classes.find((item) => item.id === classId)?.name ?? ""}
          onClear={() => list.setFilter("classId", "")}
        />
      ) : null}
      {subjectId !== "" ? (
        <FilterChip
          name={terms.subject.one}
          label={subjects.find((item) => item.id === subjectId)?.name ?? ""}
          onClear={() => list.setFilter("subjectId", "")}
        />
      ) : null}
    </>
  );
}
