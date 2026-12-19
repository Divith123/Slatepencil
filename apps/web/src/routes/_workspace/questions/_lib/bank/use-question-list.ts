import type { QuestionListDto } from "@/lib/domain/questions";

import { usePagedList } from "@/lib/lists/paged-list";
import { fetchQuestions } from "./questions-api";
import type { QuestionFilters } from "../types";

const NO_FILTERS = {
  subjectId: "",
  status: "",
  difficulty: "",
  tag: "",
  show: "",
} satisfies QuestionFilters;

/** The questions on screen, searched and narrowed, a page at a time. */
export function useQuestionList(initial: QuestionListDto) {
  const list = usePagedList({
    initial: { items: initial.questions, total: initial.total, meta: initial.counts },
    defaultFilters: NO_FILTERS,
    fetchPage: fetchQuestions,
    failure: "The questions could not be loaded.",
  });
  return { ...list, questions: list.items, counts: list.meta ?? initial.counts };
}
