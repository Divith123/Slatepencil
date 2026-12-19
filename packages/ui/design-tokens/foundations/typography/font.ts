import { token } from "../../token";
import { typography, type TypeRole } from "../metrics";
import { NOTO_SANS } from "./families";

const size = (role: TypeRole) => token(`${typography[role].size / 16}rem`);
export const FONT_TOKENS = {
  color: {
    primary: token({
      light: "color(display-p3 0.000 0.000 0.000)",
      dark: "color(display-p3 0.808 0.812 0.824)",
    }),
    secondary: token({
      light: "color(display-p3 0.264 0.316 0.400)",
      dark: "color(display-p3 0.663 0.671 0.686)",
    }),
    tertiary: token({
      light: "color(display-p3 0.264 0.316 0.400)",
      dark: "color(display-p3 0.588 0.600 0.620)",
    }),
    light: token({
      light: "color(display-p3 0.264 0.316 0.400)",
      dark: "color(display-p3 0.588 0.600 0.620)",
    }),
    extraLight: token({
      light: "color(display-p3 0.031 0.059 0.129 / 0.290)",
      dark: "color(display-p3 0.898 0.914 0.965 / 0.251)",
    }),
    inverted: token({
      light: "color(display-p3 1.000 1.000 1.000)",
      dark: "color(display-p3 0.122 0.122 0.129)",
    }),
    danger: token({
      light: "color(display-p3 0.644 0.176 0.247)",
      dark: "color(display-p3 0.992 0.596 0.569)",
    }),
    success: token({
      light: "color(display-p3 0.222 0.441 0.310)",
      dark: "color(display-p3 0.702 0.875 0.447)",
    }),
    warning: token({
      light: "color(display-p3 0.552 0.328 0.127)",
      dark: "color(display-p3 0.984 0.784 0.157)",
    }),
    information: token({
      light: "color(display-p3 0.179 0.317 0.592)",
      dark: "color(display-p3 0.561 0.722 0.965)",
    }),
    discovery: token({
      light: "color(display-p3 0.502 0.247 0.647)",
      dark: "color(display-p3 0.847 0.627 0.969)",
    }),
    accent: token({
      light: "color(display-p3 0.149 0.359 0.825)",
      dark: "color(display-p3 0.400 0.616 0.945)",
    }),
  },
  size: {
    xxs: size("overline"),
    xs: size("caption"),
    sm: size("bodySmall"),
    md: size("body"),
    lg: size("bodyLarge"),
    headingSm: size("h6"),
    xl: size("h5"),
    xxl: size("h4"),
    xxxl: size("h3"),
    xxxxl: size("h2"),
    display: size("h2"),
    displayLg: size("h1"),
    displayXl: size("display"),
    hero: size("display"),
  },
  weight: {
    regular: token("400", { unit: "number" }),
    medium: token("500", { unit: "number" }),
    semiBold: token("600", { unit: "number" }),
    heading: token("650", { unit: "number" }),
    bold: token("700", { unit: "number" }),
  },
  family: token(NOTO_SANS),
};
