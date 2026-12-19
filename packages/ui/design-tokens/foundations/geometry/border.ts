import { FONT_TOKENS } from "../typography/font";
import { token } from "../../token";

const SM_RADIUS = token("4px");
const MD_RADIUS = token("8px");

export const BORDER_TOKENS = {
  width: {
    default: token("1px"),
    focused: token("2px"),
    selected: token("2px"),
  },
  color: {
    strong: token({
      light: "color(display-p3 0.867 0.886 0.915)",
      dark: "color(display-p3 0.890 0.894 0.949 / 0.122)",
    }),
    medium: token({
      light: "color(display-p3 0.867 0.886 0.915)",
      dark: "color(display-p3 0.890 0.894 0.949 / 0.122)",
    }),
    light: token({
      light: "color(display-p3 0.898 0.898 0.880)",
      dark: "color(display-p3 0.890 0.894 0.949 / 0.080)",
    }),
    secondaryInverted: token({
      light: "color(display-p3 1.000 1.000 1.000 / 0.240)",
      dark: "color(display-p3 0.000 0.000 0.000 / 0.240)",
    }),
    /** The strong ink line: the current tab's underline, a step's ring. */
    inverted: FONT_TOKENS.color.primary,
    danger: token({
      light: "color(display-p3 0.644 0.176 0.247)",
      dark: "color(display-p3 0.945 0.357 0.314)",
    }),
    warning: token({
      light: "color(display-p3 0.552 0.328 0.127)",
      dark: "color(display-p3 0.965 0.537 0.035)",
    }),
    success: token({
      light: "color(display-p3 0.222 0.441 0.310)",
      dark: "color(display-p3 0.510 0.710 0.212)",
    }),
    information: token({
      light: "color(display-p3 0.179 0.317 0.592)",
      dark: "color(display-p3 0.275 0.533 0.925)",
    }),
    discovery: token({
      light: "color(display-p3 0.686 0.349 0.882)",
      dark: "color(display-p3 0.749 0.388 0.953)",
    }),
    accent: token({
      light: "color(display-p3 0.149 0.359 0.825)",
      dark: "color(display-p3 0.400 0.616 0.945)",
    }),
    focused: token({
      light: "color(display-p3 0.174 0.409 0.964)",
      dark: "color(display-p3 0.561 0.722 0.965)",
    }),
    input: token({
      light: "color(display-p3 0.416 0.480 0.590)",
      dark: "color(display-p3 0.494 0.506 0.533)",
    }),
    selected: token({
      light: "color(display-p3 0.149 0.359 0.825)",
      dark: "color(display-p3 0.400 0.616 0.945)",
    }),
    bold: token({
      light: "color(display-p3 0.490 0.506 0.541)",
      dark: "color(display-p3 0.494 0.506 0.533)",
    }),
    disabled: token({
      light: "color(display-p3 0.020 0.082 0.141 / 0.059)",
      dark: "color(display-p3 0.808 0.808 0.851 / 0.071)",
    }),
    brand: token({
      light: "color(display-p3 0.149 0.359 0.825)",
      dark: "color(display-p3 0.400 0.616 0.945)",
    }),
  },
  radius: {
    square: token("0px"),
    card: token("12px"),
    panel: token("21px"),
    xs: token("2px"),
    sm: SM_RADIUS,
    md: MD_RADIUS,
    smRound: SM_RADIUS,
    mdRound: MD_RADIUS,
    lg: token("16px"),
    xl: token("20px"),
    xxl: token("40px"),
    pill: token("999px"),
    rounded: token("100%"),
  },
};
