/** Sizes in CSS pixels at the default browser font size and in native points. */
export const typography = {
  display: { size: 48, weight: 700, leading: 1.2 },
  h1: { size: 40, weight: 700, leading: 1.2 },
  h2: { size: 32, weight: 650, leading: 1.2 },
  h3: { size: 26, weight: 600, leading: 1.2 },
  h4: { size: 22, weight: 600, leading: 1.2 },
  h5: { size: 20, weight: 600, leading: 1.2 },
  h6: { size: 18, weight: 600, leading: 1.2 },
  bodyLarge: { size: 17, weight: 400, leading: 1.4 },
  body: { size: 15, weight: 400, leading: 1.4 },
  bodySmall: { size: 14, weight: 400, leading: 1.4 },
  labelLarge: { size: 17, weight: 600, leading: 1.4 },
  label: { size: 14, weight: 600, leading: 1.4 },
  labelSmall: { size: 12, weight: 600, leading: 1.4 },
  caption: { size: 12, weight: 400, leading: 1.4 },
  overline: { size: 10, weight: 600, leading: 1.4 },
  code: { size: 14, weight: 400, leading: 1.4 },
  numeric: { size: 15, weight: 500, leading: 1.4 },
} as const;

export type TypeRole = keyof typeof typography;

/** Keep the spacing variable keys stable for existing component and layout styles. */
export const spacing = {
  0: 0,
  0.5: 2,
  1: 4,
  1.25: 5,
  1.5: 6,
  2: 8,
  2.5: 10,
  3: 12,
  4: 16,
  5: 20,
  6: 24,
  8: 32,
  10: 40,
  12: 48,
  16: 64,
  20: 80,
  24: 96,
  32: 128,
} as const;
