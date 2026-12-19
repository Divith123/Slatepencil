import { type ComponentPropsWithRef, type ReactNode } from "react";

export const SIDE_PANEL_SIZES = { min: 320, max: 600, default: 400 } as const;

export type SidePanelRootProps = Omit<ComponentPropsWithRef<"aside">, "children"> & {
  open: boolean;
  /** Width in pixels; kept between 320 and 600. */
  width?: number;
  /** Called with the new width once a drag on the left edge ends. */
  onWidthChange?: (width: number) => void;
  /** Names the panel for assistive technology. */
  "aria-label": string;
  children: ReactNode;
};

export type SidePanelTopBarProps = Omit<ComponentPropsWithRef<"div">, "children"> & {
  /** Before the title: usually what the panel is about, as a chip. */
  start?: ReactNode;
  /** Controls at the end: options, close. */
  end?: ReactNode;
};

export type SidePanelBodyProps = ComponentPropsWithRef<"div">;

export type SidePanelFooterProps = ComponentPropsWithRef<"div">;
