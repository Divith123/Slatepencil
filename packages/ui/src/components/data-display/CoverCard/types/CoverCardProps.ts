import { type ComponentProps } from "react";

export type CoverCardProps = Omit<ComponentProps<"div">, "children"> & {
  /** Image shown in the light theme. */
  lightSrc: string;
  /** Image shown in the dark theme. */
  darkSrc: string;
  /** Height of the picture in pixels. */
  height?: number;
};
