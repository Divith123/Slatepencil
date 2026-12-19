import { type ThemeColor, themeCssVariables } from "../../../../../theme";

export const getColorFromTheme = (themeColor: ThemeColor, shade: number): string => {
  const colorMap = themeCssVariables.color as unknown as Record<string, string>;
  const key = `${themeColor}${shade}`;
  return colorMap[key] ?? themeCssVariables.tag.text[themeColor];
};
