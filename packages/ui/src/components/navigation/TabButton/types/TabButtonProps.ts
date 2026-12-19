import { type ButtonProps } from "../../../actions/Button/types/ButtonProps";
import { type TabsTabProps } from "../../Tabs/types/TabsTabProps";

export type TabButtonProps = Omit<
  ButtonProps,
  | "variant"
  | "color"
  | "width"
  | "corners"
  | "loading"
  | "loadingPosition"
  | "elevation"
  | "shortcut"
  | "shortcutJoinLabel"
> &
  Pick<TabsTabProps, "badge"> & {
    active?: boolean;
  };
