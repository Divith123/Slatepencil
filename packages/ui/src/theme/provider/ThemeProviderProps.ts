import { type ReactNode } from "react";

import { type THEME_LIGHT } from "../generated/constants/ThemeLight";
import { type ThemeOverrides } from "./ThemeOverrides";
import { type ThemeType } from "../generated/themeTypes";

export type ThemeProviderProps = {
  children: ReactNode;
  colorScheme: "light" | "dark";
  applyToRoot?: boolean;
  overrides?: ThemeOverrides;
  className?: string;
  scale?: number;
  theme?: ThemeType | typeof THEME_LIGHT;
};
