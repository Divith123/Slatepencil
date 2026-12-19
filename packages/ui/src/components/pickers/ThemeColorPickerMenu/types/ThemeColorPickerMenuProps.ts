import { type ThemeColor } from "../../../../theme";

export type ThemeColorPickerMenuProps = {
  selectedColor: ThemeColor;
  onSelectColor: (color: ThemeColor) => void;
  /** Placeholder and accessible name of the search box. */
  searchLabel?: string;
};
