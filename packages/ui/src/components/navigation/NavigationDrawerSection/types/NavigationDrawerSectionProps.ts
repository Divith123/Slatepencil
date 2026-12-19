import { type ComponentProps, type ReactNode } from "react";

export type NavigationDrawerSectionProps = Omit<ComponentProps<"div">, "title"> & {
  /** Small heading above the items. Hidden when the drawer is collapsed. */
  title?: string;
  /** Whether the items are shown. Only used with `onOpenChange`; ignored while the drawer is collapsed. */
  open?: boolean;
  /** Makes the title a button that opens and closes the section. */
  onOpenChange?: (open: boolean) => void;
  /** Control at the end of the title row, such as an add button. */
  action?: ReactNode;
  /** Show the action only on hover or focus, or always. */
  actionVisibility?: "hover" | "always";
};
