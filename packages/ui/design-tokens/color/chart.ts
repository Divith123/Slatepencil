import { token } from "../token";

export const CHART_TOKENS = {
  brand: token({
    light: "color(display-p3 0.208 0.490 0.910)",
    dark: "color(display-p3 0.275 0.533 0.925)",
  }),
  neutral: token({
    light: "color(display-p3 0.549 0.561 0.592)",
    dark: "color(display-p3 0.588 0.600 0.620)",
  }),
  categorical: {
    "1": token({
      light: "color(display-p3 0.208 0.490 0.910)",
      dark: "color(display-p3 0.275 0.533 0.925)",
    }),
    "2": token({
      light: "color(display-p3 0.510 0.710 0.212)",
      dark: "color(display-p3 0.416 0.604 0.137)",
    }),
    "3": token({
      light: "color(display-p3 0.749 0.388 0.953)",
      dark: "color(display-p3 0.686 0.349 0.882)",
    }),
    "4": token({
      light: "color(display-p3 0.965 0.537 0.035)",
      dark: "color(display-p3 0.878 0.424 0.000)",
    }),
    "5": token({
      light: "color(display-p3 0.082 0.345 0.737)",
      dark: "color(display-p3 0.071 0.196 0.388)",
    }),
    "6": token({
      light: "color(display-p3 0.588 0.290 0.753)",
      dark: "color(display-p3 0.502 0.247 0.647)",
    }),
    "7": token({
      light: "color(display-p3 0.259 0.698 0.843)",
      dark: "color(display-p3 0.157 0.596 0.741)",
    }),
    "8": token({
      light: "color(display-p3 0.741 0.357 0.000)",
      dark: "color(display-p3 0.478 0.231 0.000)",
    }),
  },
  status: {
    neutral: token({
      light: "color(display-p3 0.549 0.561 0.592)",
      dark: "color(display-p3 0.588 0.600 0.620)",
    }),
    danger: token({
      light: "color(display-p3 0.886 0.282 0.239)",
      dark: "color(display-p3 0.945 0.357 0.314)",
    }),
    warning: token({
      light: "color(display-p3 0.965 0.537 0.035)",
      dark: "color(display-p3 0.878 0.424 0.000)",
    }),
    success: token({
      light: "color(display-p3 0.510 0.710 0.212)",
      dark: "color(display-p3 0.416 0.604 0.137)",
    }),
    information: token({
      light: "color(display-p3 0.208 0.490 0.910)",
      dark: "color(display-p3 0.275 0.533 0.925)",
    }),
    discovery: token({
      light: "color(display-p3 0.749 0.388 0.953)",
      dark: "color(display-p3 0.686 0.349 0.882)",
    }),
  },
};
