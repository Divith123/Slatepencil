export type SearchableSelectOption = {
  value: string;
  label: string;
  /** Extra words that find the option without being shown, such as aliases. */
  search?: string;
};
