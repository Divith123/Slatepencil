import { usePagedList } from "@/lib/lists/paged-list";
import { useTerms } from "@/lib/institution/terms-context";
import { lower } from "@/lib/institution/terms";
import { fetchStudents, type StudentSort, type StudentSummary } from "@/lib/directory/students";

const DEFAULT_FILTERS: { classId: string; status: string; sort: StudentSort } = {
  classId: "",
  status: "",
  sort: "name",
};

/** The students on screen, searched, filtered and sorted, a page at a time. */
export function useStudentList(initial: { students: StudentSummary[]; total: number }) {
  const terms = useTerms();
  const list = usePagedList({
    initial: { items: initial.students, total: initial.total },
    defaultFilters: DEFAULT_FILTERS,
    fetchPage: fetchStudents,
    failure: `The ${lower(terms.person.many)} could not be loaded.`,
  });
  return { ...list, students: list.items };
}
