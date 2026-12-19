import { type CommandPaletteGroup } from "./CommandPaletteGroup";

export type CommandPaletteProps = {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  groups: readonly CommandPaletteGroup[];
  /** Accessible name of the dialog and the list. */
  label?: string;
  placeholder?: string;
  /** Shown when nothing matches the query. */
  emptyLabel?: string;
};
