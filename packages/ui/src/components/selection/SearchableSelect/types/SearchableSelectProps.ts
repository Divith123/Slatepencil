import { type ComponentProps } from "react";

import { type InputSize } from "../../../inputs/types/InputSize";

import { type SearchableSelectOption } from "./SearchableSelectOption";

export type SearchableSelectProps = Omit<
  ComponentProps<"button">,
  "value" | "onChange" | "children" | "type"
> & {
  options: readonly SearchableSelectOption[];
  /** `value` of the chosen option, or an empty string when nothing is chosen. */
  value: string;
  onValueChange: (value: string) => void;
  placeholder?: string;
  searchPlaceholder?: string;
  /** Shown when no option matches the search. */
  emptyLabel?: string;
  /**
   * Label of the chosen value when it is not in `options`, for lists loaded from a server a
   * page at a time.
   */
  selectedLabel?: string;
  /**
   * Called as the search changes. Pass it when `options` come from a server: the list is then
   * shown as given instead of being filtered here.
   */
  onSearchChange?: (query: string) => void;
  size?: InputSize;
};
