import { type ComponentProps, type ReactNode } from "react";

export type AppRailProps = Omit<ComponentProps<"nav">, "children"> & {
  /** Accessible name of the rail, for example "Areas". */
  "aria-label": string;
  /** Top group: the areas of the app, usually `AppRailItem`s. */
  children?: ReactNode;
  /** Bottom group, pinned to the foot of the rail: help, profile, expand. */
  footer?: ReactNode;
};
