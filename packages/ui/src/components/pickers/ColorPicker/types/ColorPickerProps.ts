import { type ReactElement } from "react";

export type ColorPickerProps = {
  /** Selected colour as a hex string, or nothing when nothing is picked yet. */
  value?: string | null;
  onChange?: (value: string) => void;
  /** Swatch colours listed above the custom colour input. */
  presets?: readonly string[];
  disabled?: boolean;
  /** Element that opens the popover. It is cloned and wired as the trigger. */
  children: ReactElement;
  /** Heading of the popover. */
  title?: string;
  className?: string;
};
