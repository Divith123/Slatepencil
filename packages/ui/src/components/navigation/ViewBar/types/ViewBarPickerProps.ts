import { type ReactNode } from "react";

export type ViewBarOption = { id: string; label: string };

type ViewBarPickerBase = {
  /** Text of the button: "Filter", "Sort". */
  label: string;
  icon: ReactNode;
  /** Heading of the list that opens. */
  title: string;
  options: readonly ViewBarOption[];
  /** Marks the button as in use, for example when a filter is on. */
  active?: boolean;
};

export type ViewBarPickerProps = ViewBarPickerBase &
  (
    | { multiple?: false; value: string; onValueChange: (value: string) => void }
    | { multiple: true; value: readonly string[]; onValueChange: (value: string[]) => void }
  );

export type ViewBarMenuItem = {
  id: string;
  label: string;
  icon?: ReactNode;
  onSelect: () => void;
};

export type ViewBarMenuProps = {
  label: string;
  icon: ReactNode;
  items: readonly ViewBarMenuItem[];
};
