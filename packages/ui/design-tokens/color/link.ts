import { token } from "../token";
import { FONT_TOKENS } from "../foundations/typography/font";

export const LINK_TOKENS = {
  color: token({
    light: "color(display-p3 0.149 0.359 0.825)",
    dark: "color(display-p3 0.400 0.616 0.945)",
  }),
  pressed: token({
    light: "color(display-p3 0.174 0.409 0.964)",
    dark: "color(display-p3 0.561 0.722 0.965)",
  }),
  visited: token({
    light: "color(display-p3 0.502 0.247 0.647)",
    dark: "color(display-p3 0.847 0.627 0.969)",
  }),
  visitedPressed: token({
    light: "color(display-p3 0.282 0.141 0.365)",
    dark: "color(display-p3 0.969 0.592 0.824)",
  }),
  danger: FONT_TOKENS.color.danger,
};
