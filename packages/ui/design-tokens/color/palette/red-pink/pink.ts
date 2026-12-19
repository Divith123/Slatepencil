import { token } from "../../../token";

export const PINK_COLOR_TOKENS = {
  scale: {
    pink1: token({
      light: "color(display-p3 0.997 0.985 0.992)",
      dark: "color(display-p3 0.078 0.056 0.070)",
    }),
    pink2: token({
      light: "color(display-p3 0.993 0.962 0.979)",
      dark: "color(display-p3 0.115 0.076 0.097)",
    }),
    pink3: token({
      light: "color(display-p3 0.984 0.905 0.961)",
      dark: "color(display-p3 0.204 0.104 0.166)",
    }),
    pink4: token({
      light: "color(display-p3 0.976 0.856 0.940)",
      dark: "color(display-p3 0.269 0.131 0.219)",
    }),
    pink5: token({
      light: "color(display-p3 0.967 0.796 0.911)",
      dark: "color(display-p3 0.334 0.158 0.269)",
    }),
    pink6: token({
      light: "color(display-p3 0.959 0.737 0.874)",
      dark: "color(display-p3 0.404 0.195 0.327)",
    }),
    pink7: token({
      light: "color(display-p3 0.928 0.654 0.819)",
      dark: "color(display-p3 0.499 0.246 0.408)",
    }),
    pink8: token({
      light: "color(display-p3 0.874 0.535 0.746)",
      dark: "color(display-p3 0.638 0.314 0.524)",
    }),
    // #ED1164: white on it is 4.3:1 (the old step-9 pink was 4.24:1) — fine for UI
    // components (3:1), not for small text. Shared by both schemes. A plain hue for tags and
    // categories; the brand is the accent scale (purple).
    pink9: token("color(display-p3 0.853 0.201 0.397)"),
    pink10: token({
      light: "color(display-p3 0.680 0.257 0.541)",
      dark: "color(display-p3 0.798 0.381 0.650)",
    }),
    pink11: token({
      light: "color(display-p3 0.599 0.203 0.471)",
      dark: "color(display-p3 0.891 0.568 0.766)",
    }),
    pink12: token({
      light: "color(display-p3 0.281 0.112 0.222)",
      dark: "color(display-p3 0.948 0.825 0.894)",
    }),
  },
  transparent: {
    pink1: token({
      light: "color(display-p3 0.920 0.283 0.592 / 0.020)",
      dark: "color(display-p3 0.795 0.168 0.283 / 0.020)",
    }),
    pink2: token({
      light: "color(display-p3 0.917 0.200 0.500 / 0.039)",
      dark: "color(display-p3 0.920 0.283 0.592 / 0.059)",
    }),
    pink3: token({
      light: "color(display-p3 0.917 0.200 0.627 / 0.098)",
      dark: "color(display-p3 0.919 0.324 0.674 / 0.165)",
    }),
    pink4: token({
      light: "color(display-p3 0.918 0.207 0.627 / 0.153)",
      dark: "color(display-p3 0.909 0.349 0.700 / 0.243)",
    }),
    pink5: token({
      light: "color(display-p3 0.918 0.205 0.608 / 0.216)",
      dark: "color(display-p3 0.917 0.366 0.708 / 0.318)",
    }),
    pink6: token({
      light: "color(display-p3 0.917 0.200 0.565 / 0.275)",
      dark: "color(display-p3 0.923 0.398 0.727 / 0.396)",
    }),
    pink7: token({
      light: "color(display-p3 0.860 0.188 0.519 / 0.365)",
      dark: "color(display-p3 0.925 0.425 0.743 / 0.506)",
    }),
    pink8: token({
      light: "color(display-p3 0.784 0.167 0.498 / 0.490)",
      dark: "color(display-p3 0.926 0.442 0.754 / 0.667)",
    }),
    pink9: token({
      light: "color(display-p3 0.675 0.138 0.461 / 0.733)",
      dark: "color(display-p3 0.921 0.373 0.737 / 0.796)",
    }),
    pink10: token({
      light: "color(display-p3 0.610 0.120 0.422 / 0.784)",
      dark: "color(display-p3 0.925 0.438 0.754 / 0.851)",
    }),
    pink11: token({
      light: "color(display-p3 0.534 0.100 0.376 / 0.839)",
      dark: "color(display-p3 0.943 0.601 0.809 / 0.941)",
    }),
    pink12: token({
      light: "color(display-p3 0.209 0.019 0.141 / 0.902)",
      dark: "color(display-p3 0.974 0.845 0.917 / 0.973)",
    }),
  },
};
