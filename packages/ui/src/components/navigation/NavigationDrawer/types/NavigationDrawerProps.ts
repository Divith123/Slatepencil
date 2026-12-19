import { type ComponentProps, type ReactNode } from "react";

export type NavigationDrawerProps = Omit<ComponentProps<"div">, "children"> & {
  /** Full width when true, an icon rail when false. */
  expanded: boolean;
  onExpandedChange: (expanded: boolean) => void;
  /** Width in px while expanded. */
  width: number;
  /** Called once, with the final width, when a drag ends. */
  onWidthChange: (width: number) => void;
  /** Smallest width the drag handle allows, in px. */
  minWidth?: number;
  /** Largest width the drag handle allows, in px. */
  maxWidth?: number;
  /**
   * An `AppRail` that sits on the leading edge, outside the resizable panel. It stays when the
   * panel is collapsed; the collapsed panel then hides completely instead of shrinking to icons.
   */
  rail?: ReactNode;
  /** Fixed row above the scrolling body, usually a `NavigationDrawerHeader`. */
  header?: ReactNode;
  /** Fixed content below the scrolling body. */
  footer?: ReactNode;
  /** Accessible name of the drag handle. */
  resizeLabel?: string;
  /** Scrolling body, usually `NavigationDrawerSection`s. */
  children?: ReactNode;
};
