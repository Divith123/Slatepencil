/** What the list of questions is narrowed by; an empty value means no narrowing. */
export interface QuestionFilters extends Record<string, string> {
  subjectId: string;
  /** `active` or `retired`. */
  status: string;
  /** `easy`, `medium` or `hard`. */
  difficulty: string;
  tag: string;
  /** `review` for what waits for a second person, `mine` for what the viewer wrote. */
  show: string;
}

export interface SubjectChoice {
  id: string;
  name: string;
  code: string;
}
