import { type ThemeType } from "../generated/themeTypes";

export type ThemeContextType = {
  theme: ThemeType;
  colorScheme: "light" | "dark";
  explicitTheme?: ThemeType;
};
