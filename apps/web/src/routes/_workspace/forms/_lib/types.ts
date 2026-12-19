/** What the list of forms is narrowed by; an empty value means no narrowing. */
export interface FormFilters extends Record<string, string> {
  /** `draft`, `open` or `closed`. */
  status: string;
  /** `form`, `survey`, `poll` or `consent`. */
  kind: string;
}

/** What the list of recipients is narrowed by. `formId` names whose recipients they are. */
export interface RecipientFilters extends Record<string, string> {
  formId: string;
  state: string;
}

export interface ResponseFilters extends Record<string, string> {
  formId: string;
}
