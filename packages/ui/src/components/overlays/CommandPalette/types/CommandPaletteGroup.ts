import { type CommandPaletteItem } from "./CommandPaletteItem";

export type CommandPaletteGroup = {
  id: string;
  label: string;
  items: readonly CommandPaletteItem[];
};
