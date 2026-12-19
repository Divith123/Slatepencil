import { token } from "../../token";

export const BOX_SHADOW_TOKENS = {
  color: token({
    light: "color(display-p3 0.000 0.000 0.000 / 0.039)",
    dark: "color(display-p3 0.000 0.000 0.000 / 0.600)",
  }),
  // Elevation ladder, light scheme: light = level 1, strong = level 2, bottomPanel = level 3,
  // superHeavy = level 5. Dark values keep the existing shadows.
  light: token({
    light: "0px 1px 3px 0px color(display-p3 0.000 0.000 0.000 / 0.120)",
    dark: "0px 2px 4px 0px color(display-p3 0.000 0.000 0.000 / 0.040), 0px 0px 4px 0px color(display-p3 0.000 0.000 0.000 / 0.080)",
  }),
  sidebar: token({
    light: "-4px 4px 4px 0px color(display-p3 0.000 0.000 0.000 / 0.005)",
    dark: "-4px 4px 4px 0px color(display-p3 0.000 0.000 0.000 / 0.030)",
  }),
  bottomPanel: token({
    light: "0px 6px 12px 0px color(display-p3 0.000 0.000 0.000 / 0.180)",
    dark: "0px 0px 20px 0px color(display-p3 0.000 0.000 0.000 / 0.100)",
  }),
  strong: token({
    light: "0px 3px 6px 0px color(display-p3 0.000 0.000 0.000 / 0.160)",
    dark: "2px 4px 16px 0px color(display-p3 0.000 0.000 0.000 / 0.160), 0px 2px 4px 0px color(display-p3 0.000 0.000 0.000 / 0.080)",
  }),
  underline: token({
    light: "0px 1px 0px 0px color(display-p3 0.000 0.000 0.000 / 0.361)",
    dark: "0px 1px 0px 0px color(display-p3 0.000 0.000 0.000 / 0.320)",
  }),
  superHeavy: token({
    light: "0px 16px 32px 0px color(display-p3 0.000 0.000 0.000 / 0.240)",
    dark: "2px 4px 16px 0px color(display-p3 0.000 0.000 0.000 / 0.120), 0px 2px 4px 0px color(display-p3 0.000 0.000 0.000 / 0.040)",
  }),
};
