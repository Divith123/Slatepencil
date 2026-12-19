/** What the list of conversations is narrowed by; an empty value means no narrowing. */
export interface ConversationFilters extends Record<string, string> {
  /** `mine`, `unassigned` or `all`. */
  scope: string;
  /** `open` or `closed`. */
  status: string;
  /** `1` for the ones with something new in them. */
  unread: string;
}
