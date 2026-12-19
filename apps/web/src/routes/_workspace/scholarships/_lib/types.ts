/** What the list of applications is narrowed by; an empty value means no narrowing. */
export interface AwardFilters extends Record<string, string> {
  /** `pending`, `approved`, `rejected` or `revoked`. */
  status: string;
  schemeId: string;
}
