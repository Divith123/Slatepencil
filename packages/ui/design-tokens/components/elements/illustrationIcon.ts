import { COLOR_TOKENS } from "../../color";
import { GRAY_SCALE_TOKENS } from "../../color/grayScale";
import { token } from "../../token";
export const ILLUSTRATION_ICON_TOKENS = {
  color: {
    pink: token({ light: COLOR_TOKENS.pink8.light, dark: COLOR_TOKENS.pink10.dark }),
    gray: token({
      light: "color(display-p3 0.600 0.600 0.600)",
      dark: "color(display-p3 0.400 0.400 0.400)",
    }),
  },
  fill: {
    pink: token({ light: COLOR_TOKENS.pink5.light, dark: COLOR_TOKENS.pink12.dark }),
    gray: GRAY_SCALE_TOKENS.gray5,
  },
};
