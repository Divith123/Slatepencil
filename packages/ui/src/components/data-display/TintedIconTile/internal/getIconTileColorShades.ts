import { TINTED_ICON_TILE_COLOR_SHADES } from "./constants/tintedIconTileColorShades.constant";
import { getColorFromTheme } from "./utils/getColorFromTheme";
import { parseThemeColor } from "../../../../utilities";

export type IconTileColorShades = {
  backgroundColor: string;
  iconColor: string;
  borderColor: string;
};

export const getIconTileColorShades = (color: string | null | undefined): IconTileColorShades => {
  const themeColor = parseThemeColor(color);
  return {
    backgroundColor: getColorFromTheme(themeColor, TINTED_ICON_TILE_COLOR_SHADES.background),
    iconColor: getColorFromTheme(themeColor, TINTED_ICON_TILE_COLOR_SHADES.icon),
    borderColor: getColorFromTheme(themeColor, TINTED_ICON_TILE_COLOR_SHADES.border),
  };
};
