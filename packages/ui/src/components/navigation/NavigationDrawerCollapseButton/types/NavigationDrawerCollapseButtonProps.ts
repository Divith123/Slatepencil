import { type LightIconButtonProps } from "../../../actions/LightIconButton/types/LightIconButtonProps";

export type NavigationDrawerCollapseButtonProps = Omit<
  LightIconButtonProps,
  "children" | "aria-label" | "tooltip"
> & {
  /** `collapse` sits inside the drawer, `expand` sits in the page header while it is collapsed. */
  action?: "collapse" | "expand";
  /** Accessible name and tooltip. Defaults to "Collapse navigation" or "Expand navigation". */
  label?: string;
};
