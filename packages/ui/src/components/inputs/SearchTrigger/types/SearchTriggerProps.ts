import { type ComponentProps } from "react";

import { type ShortcutDefinition } from "../../../typography/Shortcut/types/ShortcutDefinition";

export type SearchTriggerProps = Omit<ComponentProps<"button">, "children"> & {
  /** The prompt shown in the field. Screen readers hear it after "Search". */
  placeholder: string;
  /** The keys that also open the search, shown at the end on a desktop. */
  shortcut?: ShortcutDefinition;
};
