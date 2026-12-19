import { usePagedList } from "@/lib/lists/paged-list";
import { fetchHomework } from "./homework-api";
import type { Homework, HomeworkQuery } from "./types";

/** The assignments on screen, searched and narrowed by group, subject and day, a page at a time. */
export function useHomeworkList(initial: { assignments: Homework[]; total: number }) {
  const list = usePagedList({
    initial: { items: initial.assignments, total: initial.total },
    defaultFilters: { classId: "", subjectId: "", due: "" } satisfies Omit<HomeworkQuery, "q">,
    fetchPage: fetchHomework,
    failure: "The assignments could not be loaded.",
  });
  return { ...list, assignments: list.items };
}
