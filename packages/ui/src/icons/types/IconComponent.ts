import type { CSSProperties, FunctionComponent } from "react";

export type IconComponentProps = {
  className?: string;
  style?: CSSProperties;
  size?: number | string;
  color?: string;
  "aria-hidden"?: boolean;
};

export type IconComponent = FunctionComponent<IconComponentProps>;
