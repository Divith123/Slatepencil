import { token } from "../token";

const ACCENT_SCALE = {
  accent1: token({
    light: "color(display-p3 0.914 0.949 0.996)",
    dark: "color(display-p3 0.110 0.169 0.259)",
  }),
  accent2: token({
    light: "color(display-p3 0.812 0.882 0.992)",
    dark: "color(display-p3 0.071 0.196 0.388)",
  }),
  accent3: token({
    light: "color(display-p3 0.812 0.882 0.992)",
    dark: "color(display-p3 0.071 0.196 0.388)",
  }),
  accent4: token({
    light: "color(display-p3 0.678 0.796 0.984)",
    dark: "color(display-p3 0.078 0.278 0.580)",
  }),
  accent5: token({
    light: "color(display-p3 0.561 0.722 0.965)",
    dark: "color(display-p3 0.082 0.345 0.737)",
  }),
  accent6: token({
    light: "color(display-p3 0.400 0.616 0.945)",
    dark: "color(display-p3 0.082 0.345 0.737)",
  }),
  accent7: token({
    light: "color(display-p3 0.208 0.490 0.910)",
    dark: "color(display-p3 0.275 0.533 0.925)",
  }),
  accent8: token({
    light: "color(display-p3 0.561 0.722 0.965)",
    dark: "color(display-p3 0.078 0.278 0.580)",
  }),
  accent9: token({
    light: "color(display-p3 0.149 0.359 0.825)",
    dark: "color(display-p3 0.400 0.616 0.945)",
  }),
  accent10: token({
    light: "color(display-p3 0.174 0.409 0.964)",
    dark: "color(display-p3 0.561 0.722 0.965)",
  }),
  accent11: token({
    light: "color(display-p3 0.149 0.359 0.825)",
    dark: "color(display-p3 0.400 0.616 0.945)",
  }),
  accent12: token({
    light: "color(display-p3 0.110 0.169 0.259)",
    dark: "color(display-p3 0.914 0.949 0.996)",
  }),
};

export const ACCENT_TOKENS = {
  primary: token({
    light: "color(display-p3 0.149 0.359 0.825)",
    dark: "color(display-p3 0.400 0.616 0.945)",
  }),
  secondary: token({
    light: "color(display-p3 0.812 0.882 0.992)",
    dark: "color(display-p3 0.071 0.196 0.388)",
  }),
  tertiary: token({
    light: "color(display-p3 0.914 0.949 0.996)",
    dark: "color(display-p3 0.110 0.169 0.259)",
  }),
  quaternary: ACCENT_SCALE.accent2,
  accent3570: ACCENT_SCALE.accent8,
  accent4060: ACCENT_SCALE.accent8,
  ...ACCENT_SCALE,
  solid: token({
    light: "color(display-p3 0.149 0.359 0.825)",
    dark: "color(display-p3 0.400 0.616 0.945)",
  }),
  solidHover: token({
    light: "color(display-p3 0.174 0.409 0.964)",
    dark: "color(display-p3 0.561 0.722 0.965)",
  }),
  solidActive: token({
    light: "color(display-p3 0.078 0.278 0.580)",
    dark: "color(display-p3 0.678 0.796 0.984)",
  }),
};
