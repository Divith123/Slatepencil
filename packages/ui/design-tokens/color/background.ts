import { ACCENT_TOKENS } from "./accent";
import { FONT_TOKENS } from "../foundations/typography/font";
import { token } from "../token";

export const BACKGROUND_TOKENS = {
  primary: token({
    light: "color(display-p3 1.000 1.000 1.000)",
    dark: "color(display-p3 0.122 0.122 0.129)",
  }),
  secondary: token({
    light: "color(display-p3 0.977 0.980 0.984)",
    dark: "color(display-p3 0.094 0.098 0.102)",
  }),
  tertiary: token({
    light: "color(display-p3 0.941 0.945 0.949)",
    dark: "color(display-p3 0.188 0.192 0.204)",
  }),
  quaternary: token({
    light: "color(display-p3 1.000 1.000 1.000)",
    dark: "color(display-p3 0.141 0.145 0.157)",
  }),
  invertedPrimary: token({
    light: "color(display-p3 0.000 0.000 0.000 / 0.161)",
    dark: "color(display-p3 1.000 1.000 1.000 / 0.161)",
  }),
  invertedSecondary: token({
    light: "color(display-p3 0.000 0.000 0.000 / 0.239)",
    dark: "color(display-p3 1.000 1.000 1.000 / 0.239)",
  }),
  danger: token({
    light: "color(display-p3 0.990 0.943 0.953)",
    dark: "color(display-p3 0.259 0.133 0.122)",
  }),
  warning: token({
    light: "color(display-p3 0.993 0.958 0.918)",
    dark: "color(display-p3 0.200 0.180 0.106)",
  }),
  success: token({
    light: "color(display-p3 0.944 0.971 0.951)",
    dark: "color(display-p3 0.110 0.200 0.161)",
  }),
  information: token({
    light: "color(display-p3 0.934 0.952 0.992)",
    dark: "color(display-p3 0.110 0.169 0.259)",
  }),
  input: {
    rest: token({
      light: "color(display-p3 1.000 1.000 1.000)",
      dark: "color(display-p3 0.141 0.145 0.157)",
    }),
    hover: token({
      light: "color(display-p3 0.977 0.980 0.984)",
      dark: "color(display-p3 0.169 0.173 0.184)",
    }),
    pressed: token({
      light: "color(display-p3 1.000 1.000 1.000)",
      dark: "color(display-p3 0.141 0.145 0.157)",
    }),
  },
  selected: {
    rest: token({
      light: "color(display-p3 0.914 0.949 0.996)",
      dark: "color(display-p3 0.110 0.169 0.259)",
    }),
    hover: token({
      light: "color(display-p3 0.812 0.882 0.992)",
      dark: "color(display-p3 0.071 0.196 0.388)",
    }),
    pressed: token({
      light: "color(display-p3 0.561 0.722 0.965)",
      dark: "color(display-p3 0.082 0.345 0.737)",
    }),
    bold: {
      rest: ACCENT_TOKENS.solid,
      hover: ACCENT_TOKENS.solidHover,
      pressed: ACCENT_TOKENS.solidActive,
    },
  },
  transparent: {
    primary: token({
      light: "color(display-p3 1.000 1.000 1.000 / 0.800)",
      dark: "color(display-p3 0.122 0.122 0.129 / 0.800)",
    }),
    secondary: token({
      light: "color(display-p3 1.000 1.000 1.000 / 0.600)",
      dark: "color(display-p3 0.122 0.122 0.129 / 0.600)",
    }),
    strong: token({
      light: "color(display-p3 1.000 1.000 1.000 / 0.900)",
      dark: "color(display-p3 0.122 0.122 0.129 / 0.900)",
    }),
    medium: token({
      light: "color(display-p3 1.000 1.000 1.000 / 0.700)",
      dark: "color(display-p3 0.122 0.122 0.129 / 0.700)",
    }),
    light: token({
      light: "color(display-p3 0.090 0.090 0.090 / 0.031)",
      dark: "color(display-p3 0.741 0.741 0.741 / 0.039)",
    }),
    lighter: token({
      light: "color(display-p3 0.090 0.090 0.090 / 0.031)",
      dark: "color(display-p3 0.741 0.741 0.741 / 0.039)",
    }),
    danger: token({
      light: "color(display-p3 0.886 0.282 0.239 / 0.078)",
      dark: "color(display-p3 0.945 0.357 0.314 / 0.078)",
    }),
    accent: token({
      light: "color(display-p3 0.149 0.359 0.825 / 0.078)",
      dark: "color(display-p3 0.400 0.616 0.945 / 0.078)",
    }),
    accentLight: token({
      light: "color(display-p3 0.000 0.000 0.000 / 0.600)",
      dark: "color(display-p3 0.064 0.070 0.078 / 0.600)",
    }),
    orange: token({
      light: "color(display-p3 0.993 0.958 0.918)",
      dark: "color(display-p3 0.200 0.180 0.106)",
    }),
    success: token({
      light: "color(display-p3 0.944 0.971 0.951)",
      dark: "color(display-p3 0.110 0.200 0.161)",
    }),
  },
  overlayPrimary: token({
    light: "color(display-p3 0.000 0.000 0.000 / 0.600)",
    dark: "color(display-p3 0.064 0.070 0.078 / 0.600)",
  }),
  overlaySecondary: token({
    light: "color(display-p3 0.000 0.000 0.000 / 0.550)",
    dark: "color(display-p3 1.000 1.000 1.000 / 0.361)",
  }),
  overlayTertiary: token({
    light: "color(display-p3 0.000 0.000 0.000 / 0.161)",
    dark: "color(display-p3 1.000 1.000 1.000 / 0.200)",
  }),
  radialGradient: token({
    light:
      "radial-gradient(50% 62.62% at 50% 0%, color(display-p3 0.973 0.973 0.973) 0%, color(display-p3 1.000 1.000 1.000) 100%)",
    dark: "radial-gradient(50% 62.62% at 50% 0%, color(display-p3 0.095 0.098 0.102) 0%, color(display-p3 0.122 0.122 0.129) 100%)",
  }),
  radialGradientHover: token({
    light:
      "radial-gradient(76.32% 95.59% at 50% 0%, color(display-p3 0.973 0.973 0.973) 0%, color(display-p3 0.942 0.945 0.949) 100%)",
    dark: "radial-gradient(76.32% 95.59% at 50% 0%, color(display-p3 0.095 0.098 0.102) 0%, color(display-p3 0.189 0.192 0.203) 100%)",
  }),
  /* The bold neutral under `font.color.inverted`: the primary ink, stepping to the secondary ink on
     hover. */
  primaryInverted: FONT_TOKENS.color.primary,
  primaryInvertedHover: FONT_TOKENS.color.secondary,
  disabled: token({
    light: "color(display-p3 0.020 0.082 0.141 / 0.059)",
    dark: "color(display-p3 0.808 0.808 0.851 / 0.071)",
  }),
  code: {
    default: token({
      light: "color(display-p3 1.000 1.000 1.000)",
      dark: "color(display-p3 0.122 0.122 0.129)",
    }),
    gutter: token({
      light: "color(display-p3 0.941 0.945 0.949)",
      dark: "color(display-p3 0.188 0.192 0.204)",
    }),
    highlight: token({
      light: "color(display-p3 0.941 0.945 0.949)",
      dark: "color(display-p3 0.188 0.192 0.204)",
    }),
    addedHighlight: token({
      light: "color(display-p3 0.944 0.971 0.951)",
      dark: "color(display-p3 0.110 0.200 0.161)",
    }),
    addedLine: token({
      light: "color(display-p3 0.775 0.947 0.864 / 0.400)",
      dark: "color(display-p3 0.148 0.290 0.214 / 0.698)",
    }),
    removedHighlight: token({
      light: "color(display-p3 0.990 0.943 0.953)",
      dark: "color(display-p3 0.259 0.133 0.122)",
    }),
    removedLine: token({
      light: "color(display-p3 0.973 0.841 0.828 / 0.400)",
      dark: "color(display-p3 0.336 0.138 0.114 / 0.698)",
    }),
  },
};
