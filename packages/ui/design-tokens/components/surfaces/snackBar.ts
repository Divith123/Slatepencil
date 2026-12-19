import { ACCENT_TOKENS } from "../../color/accent";
import { COLOR_TOKENS } from "../../color";
import { GRAY_SCALE_TOKENS } from "../../color/grayScale";
import { token } from "../../token";
export const SNACK_BAR_TOKENS = {
  success: {
    color: COLOR_TOKENS.turquoise,
    backgroundColor: token({
      light: "color(display-p3 0.285 0.633 0.265 / 0.098)",
      dark: "color(display-p3 0.464 0.985 0.636 / 0.176)",
    }),
  },
  error: {
    color: COLOR_TOKENS.red,
    backgroundColor: COLOR_TOKENS.transparent.red3,
  },
  warning: {
    color: COLOR_TOKENS.orange,
    backgroundColor: token({
      light: "color(display-p3 0.946 0.630 0.224 / 0.161)",
      dark: "color(display-p3 0.926 0.396 0.169 / 0.224)",
    }),
  },
  info: {
    color: ACCENT_TOKENS.accent9,
    backgroundColor: token({
      light: "color(display-p3 0.631 0.456 0.775 / 0.180)",
      dark: "color(display-p3 0.590 0.399 0.751 / 0.220)",
    }),
  },
  default: {
    color: GRAY_SCALE_TOKENS.gray12,
    backgroundColor: COLOR_TOKENS.transparent.gray2,
  },
};
