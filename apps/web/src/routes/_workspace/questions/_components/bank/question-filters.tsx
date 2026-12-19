import { IconAlignLeft, IconFilter, IconTag, IconTarget, ViewBarPicker } from "@repo/ui";

import { FilterChip, RecordSearch } from "@/routes/_components/lists/controls/view-filters";
import { DIFFICULTY_LABELS } from "../../_lib/format";
import type { SubjectChoice } from "../../_lib/types";
import { SubjectChip, SubjectPicker } from "../subject-controls";
import type { useQuestionList } from "../../_lib/bank/use-question-list";

type List = ReturnType<typeof useQuestionList>;

const SHOW = [
  { id: "", label: "Every question" },
  { id: "review", label: "Waiting for review" },
  { id: "mine", label: "Written by me" },
];

const STATE = [
  { id: "", label: "In use and retired" },
  { id: "active", label: "In use" },
  { id: "retired", label: "Retired" },
];

const LEVEL = [
  { id: "", label: "Any level" },
  ...(["easy", "medium", "hard"] as const).map((id) => ({ id, label: DIFFICULTY_LABELS[id] })),
];

const ICON = "var(--t-icon-size-md)";

/** The controls in the view bar over the questions: search, then what to show and how to narrow it. */
export function QuestionFilters({
  list,
  subjects,
  tags,
}: {
  list: List;
  subjects: readonly SubjectChoice[];
  tags: readonly string[];
}) {
  const { show, subjectId, status, difficulty, tag } = list.filters;

  return (
    <>
      <RecordSearch
        label="Search questions"
        value={list.searchText}
        onChange={list.setSearchText}
      />
      <ViewBarPicker
        label="Show"
        title="Show"
        icon={<IconAlignLeft size={ICON} />}
        options={SHOW}
        value={show}
        active={show !== ""}
        onValueChange={(next) => list.setFilter("show", String(next))}
      />
      <SubjectPicker
        subjects={subjects}
        value={subjectId}
        onChange={(next) => list.setFilter("subjectId", next)}
      />
      <ViewBarPicker
        label="Level"
        title="Level"
        icon={<IconTarget size={ICON} />}
        options={LEVEL}
        value={difficulty}
        active={difficulty !== ""}
        onValueChange={(next) => list.setFilter("difficulty", String(next))}
      />
      <ViewBarPicker
        label="State"
        title="State"
        icon={<IconFilter size={ICON} />}
        options={STATE}
        value={status}
        active={status !== ""}
        onValueChange={(next) => list.setFilter("status", String(next))}
      />
      {tags.length > 0 || tag !== "" ? (
        <ViewBarPicker
          label="Tag"
          title="Tag"
          icon={<IconTag size={ICON} />}
          options={[
            { id: "", label: "Any tag" },
            ...(tags.includes(tag) || tag === "" ? tags : [tag, ...tags]).map((one) => ({
              id: one,
              label: one,
            })),
          ]}
          value={tag}
          active={tag !== ""}
          onValueChange={(next) => list.setFilter("tag", String(next))}
        />
      ) : null}
    </>
  );
}

/** The filters in force, as chips that take each one off. */
export function QuestionFilterChips({
  list,
  subjects,
}: {
  list: List;
  subjects: readonly SubjectChoice[];
}) {
  const { show, subjectId, status, difficulty, tag } = list.filters;

  return (
    <>
      {show !== "" ? (
        <FilterChip
          name="Show"
          label={SHOW.find((one) => one.id === show)?.label ?? show}
          onClear={() => list.setFilter("show", "")}
        />
      ) : null}
      {subjectId !== "" ? (
        <SubjectChip
          subjects={subjects}
          value={subjectId}
          onClear={() => list.setFilter("subjectId", "")}
        />
      ) : null}
      {difficulty !== "" ? (
        <FilterChip
          name="Level"
          label={LEVEL.find((one) => one.id === difficulty)?.label ?? difficulty}
          onClear={() => list.setFilter("difficulty", "")}
        />
      ) : null}
      {status !== "" ? (
        <FilterChip
          name="State"
          label={STATE.find((one) => one.id === status)?.label ?? status}
          onClear={() => list.setFilter("status", "")}
        />
      ) : null}
      {tag !== "" ? (
        <FilterChip name="Tag" label={tag} onClear={() => list.setFilter("tag", "")} />
      ) : null}
    </>
  );
}
