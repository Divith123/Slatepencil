import { BOX_SHADOW_TOKENS } from "./boxShadow";
import { token } from "../../token";

export const ELEVATION_TOKENS = {
  surface: {
    // Foundation surface ladder: default/raised = page, sunken = secondary, container = tertiary
    default: token({
      light: "color(display-p3 1.000 1.000 1.000)",
      dark: "color(display-p3 0.122 0.122 0.129)",
    }),
    sunken: token({
      light: "color(display-p3 0.973 0.973 0.973)",
      dark: "color(display-p3 0.094 0.098 0.102)",
    }),
    container: token({
      light: "color(display-p3 0.945 0.949 0.957)",
      dark: "color(display-p3 0.141 0.149 0.165)",
    }),
    raised: token({
      light: "color(display-p3 1.000 1.000 1.000)",
      dark: "color(display-p3 0.141 0.141 0.149)",
    }),
    overlay: token({
      light: "color(display-p3 1.000 1.000 1.000)",
      dark: "color(display-p3 0.169 0.173 0.184)",
    }),
  },
  shadow: {
    raised: BOX_SHADOW_TOKENS.strong,
    overlay: BOX_SHADOW_TOKENS.bottomPanel,
    overflow: BOX_SHADOW_TOKENS.underline,
  },
};
