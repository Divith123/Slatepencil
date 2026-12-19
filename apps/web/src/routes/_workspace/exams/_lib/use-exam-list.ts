import { usePagedList } from "@/lib/lists/paged-list";
import { fetchExams } from "./exams-api";
import type { Exam, ExamQuery } from "./types";
import { useTerms } from "@/lib/institution/terms-context";
import { lower } from "@/lib/institution/terms";

/** The exams on screen, searched, filtered and sorted, a page at a time. They open on `yearId`. */
export function useExamList(initial: { exams: Exam[]; total: number }, yearId: string) {
  const terms = useTerms();
  const list = usePagedList({
    initial: { items: initial.exams, total: initial.total },
    defaultFilters: { classId: "", yearId, status: "", sort: "class" } satisfies Omit<
      ExamQuery,
      "q"
    >,
    fetchPage: fetchExams,
    failure: `The ${lower(terms.exam.many)} could not be loaded.`,
  });
  return { ...list, exams: list.items };
}
