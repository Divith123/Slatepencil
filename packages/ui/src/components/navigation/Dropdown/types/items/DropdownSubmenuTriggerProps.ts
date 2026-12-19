import { type DropdownActionItemProps } from "./DropdownActionItemProps";

export type DropdownSubmenuTriggerProps = Omit<
  DropdownActionItemProps,
  "page" | "closeOnClick" | "actions" | "actionsVisibility"
> & {
  /** `hover` opens the submenu when the pointer rests on the trigger; `click` waits for a press. */
  opens?: "hover" | "click";
  delay?: number;
  closeDelay?: number;
};
