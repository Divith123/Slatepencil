import { type IconComponent } from "../../../../icons";

export type CommandPaletteItem = {
  id: string;
  label: string;
  /** Secondary text at the end of the row. It is searched too. */
  description?: string;
  icon?: IconComponent;
  /** Extra words that find the item without being shown. */
  keywords?: readonly string[];
  onSelect: () => void;
};
