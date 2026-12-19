import { useMemo } from "react";

import { IconAlignLeft, IconSchool, IconTask, ViewBar } from "@repo/ui";

import { DataGrid } from "@/routes/_components/data-grid/data-grid";
import type { GridColumn } from "@/routes/_components/data-grid/grid-types";
import { ListFallback } from "@/routes/_components/lists/states/list-message";
import { PersonName } from "@/routes/_components/records/record-table-parts";
import { PeopleName, PeopleSearch } from "@/routes/_components/lists/controls/view-filters";
import { lower } from "@/lib/institution/terms";
import { usePagedList } from "@/lib/lists/paged-list";
import { useTerms } from "@/lib/institution/terms-context";
import type { Exceptions } from "../../_lib/plan";
import { fetchStudents, type StudentSummary } from "@/lib/directory/students";
import { fullName } from "@/routes/_components/data-grid/columns/person-name";

const FILTERS = { classId: "", status: "", sort: "name" };

/**
 * Single students to keep where they are, or to let go, whatever happens to their group. Nothing
 * is saved here: the choices go with the plan when the year is started.
 */
export function PlanStudents({
  first,
  exceptions,
  onChoose,
}: {
  first: { students: StudentSummary[]; total: number };
  exceptions: Exceptions;
  onChoose: (studentId: string, choice: "group" | "repeat" | "leave") => void;
}) {
  const terms = useTerms();
  const list = usePagedList({
    initial: { items: first.students, total: first.total },
    defaultFilters: FILTERS,
    fetchPage: fetchStudents,
    failure: `The ${lower(terms.person.many)} could not be loaded.`,
  });

  const columns = useMemo<GridColumn<StudentSummary>[]>(
    () => [
      {
        id: "name",
        label: terms.person.one,
        icon: <IconAlignLeft />,
        width: 260,
        primary: true,
        render: (row) => <PersonName id={row.id} name={fullName(row)} />,
      },
      {
        id: "group",
        label: terms.group.one,
        icon: <IconSchool />,
        width: 200,
        tone: "secondary",
        render: (row) => [row.className, row.sectionName].filter(Boolean).join(" · "),
      },
      {
        id: "decision",
        label: "What happens",
        icon: <IconTask />,
        width: 220,
        render: (row) =>
          row.classId === null
            ? "Not in a group"
            : exceptions[row.id] === "repeat"
              ? "Stays where they are"
              : exceptions[row.id] === "leave"
                ? "Leaves"
                : "Goes with their group",
        editor: {
          kind: "select",
          label: "What happens",
          value: (row) => exceptions[row.id] ?? "group",
          options: (row) =>
            row.classId === null
              ? [{ value: "group", label: "Not in a group" }]
              : [
                  { value: "group", label: "Goes with their group" },
                  { value: "repeat", label: "Stays where they are" },
                  { value: "leave", label: "Leaves" },
                ],
          save: async (row, next) => {
            if (row.classId === null)
              throw new Error(
                `They are not in a ${lower(terms.group.one)}, so there is nothing to change.`,
              );
            onChoose(row.id, (next as "group" | "repeat" | "leave" | null) ?? "group");
          },
        },
      },
    ],
    [exceptions, onChoose, terms],
  );

  return (
    <>
      <ViewBar
        aria-label={`${terms.person.many} to review`}
        start={<PeopleName total={list.total} />}
        end={<PeopleSearch value={list.searchText} onChange={list.setSearchText} />}
      />
      {list.items.length === 0 && !list.loading ? (
        <ListFallback
          error={list.error}
          noMatch={`No ${lower(terms.person.many)} match this search.`}
        />
      ) : (
        <DataGrid
          label={`${terms.person.many} to review`}
          storageKey="rollover-students"
          columns={columns}
          rows={list.items}
          rowName={fullName}
          total={list.total}
          noun={lower(list.total === 1 ? terms.person.one : terms.person.many)}
          hasMore={list.items.length < list.total}
          onEndReached={list.loadMore}
        />
      )}
    </>
  );
}
