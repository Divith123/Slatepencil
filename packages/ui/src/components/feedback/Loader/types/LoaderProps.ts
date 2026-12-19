import { type HTMLAttributes, type Ref } from "react";

import { type ThemeColor } from "../../../../theme";

export type LoaderProps = Omit<HTMLAttributes<HTMLDivElement>, "color" | "children"> & {
  color?: ThemeColor;
  ref?: Ref<HTMLDivElement>;
};
