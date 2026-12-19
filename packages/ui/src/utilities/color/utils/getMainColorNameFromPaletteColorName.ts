import { type ThemeColor } from "../../../theme";

export const getMainColorNameFromPaletteColorName = (paletteColorName: string): ThemeColor => {
  return paletteColorName.replace(/\d+$/, "") as ThemeColor;
};
