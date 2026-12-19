import { type DropdownRootProps } from "../structure/DropdownRootProps";

export type DropdownSubmenuProps = Omit<
  DropdownRootProps,
  "type" | "onEscapeKeyDown" | "onInteractOutside"
> &
  Partial<Pick<DropdownRootProps, "type">>;
