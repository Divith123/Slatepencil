/**
 * The `@repo/ui` design tokens a mail is drawn with. Email clients ignore `var(--t-*)` and most of
 * them cannot read `color(display-p3 …)`, so each token the mail uses is resolved to sRGB here.
 * `test/tokens.test.ts` reads the generated light theme sheet and fails when a value below drifts from
 * it, so the tokens stay owned by `packages/ui/design-tokens/`.
 */

/** Display-P3 channels, with an alpha when the theme gives one. */
type P3 = readonly [number, number, number] | readonly [number, number, number, number];

/**
 * The light theme's value of each token, keyed by the custom property without its `--t-`: the
 * display-P3 channels, or the sRGB hex the theme writes as it is.
 */
export const TOKENS = {
  "background-primary": [1, 1, 1],
  "background-secondary": [0.977, 0.98, 0.984],
  "background-primary-inverted": [0, 0, 0],
  "border-color-medium": [0.867, 0.886, 0.915],
  "font-color-primary": [0, 0, 0],
  "font-color-tertiary": [0.264, 0.316, 0.4],
  "font-color-inverted": [1, 1, 1],
  "accent-accent3": [0.812, 0.882, 0.992],
  "accent-accent4": [0.678, 0.796, 0.984],
  "accent-accent9": [0.149, 0.359, 0.825],
  "accent-accent11": [0.149, 0.359, 0.825],
  "accent-solid": [0.149, 0.359, 0.825],
  "accent-solid-hover": [0.174, 0.409, 0.964],
  "color-yellow4": [0.992, 0.953, 0.627],
  "color-yellow9": [1, 0.92, 0.22],
  "color-sky3": [0.899, 0.963, 0.989],
  "color-sky4": [0.842, 0.937, 0.977],
  "color-orange3": [0.989, 0.938, 0.85],
  "color-orange4": [1, 0.874, 0.687],
} as const satisfies Record<string, P3 | `#${string}`>;

export type TokenName = keyof typeof TOKENS;

/** How the theme sheet writes a token's value. */
export const themeValue = (name: TokenName): string => {
  const value = TOKENS[name];
  if (typeof value === "string") return value;
  const [r, g, b, alpha] = value as P3;
  return `color(display-p3 ${r} ${g} ${b}${alpha === undefined ? "" : ` / ${alpha}`})`;
};

const toLinear = (channel: number) =>
  channel <= 0.04045 ? channel / 12.92 : ((channel + 0.055) / 1.055) ** 2.4;

const fromLinear = (channel: number) =>
  channel <= 0.0031308 ? channel * 12.92 : 1.055 * channel ** (1 / 2.4) - 0.055;

/** Display-P3 to the nearest sRGB colour, as `#rrggbb`. Mail clients cannot blend, so a translucent
 *  colour is laid on the white card first, as the browser would draw it there. */
export function p3ToHex([r, g, b, alpha = 1]: P3): string {
  const onWhite = (channel: number) => channel * alpha + (1 - alpha);
  const [lr, lg, lb] = [toLinear(onWhite(r)), toLinear(onWhite(g)), toLinear(onWhite(b))] as const;
  const srgb = [
    1.2249401 * lr - 0.2249404 * lg,
    -0.0420569 * lr + 1.0420571 * lg,
    -0.0196376 * lr - 0.0786361 * lg + 1.0982735 * lb,
  ];
  return `#${srgb
    .map((channel) =>
      Math.round(Math.min(1, Math.max(0, fromLinear(Math.min(1, Math.max(0, channel))))) * 255)
        .toString(16)
        .padStart(2, "0"),
    )
    .join("")}`;
}

const hex = (name: TokenName): string => {
  const value = TOKENS[name];
  return typeof value === "string" ? value : p3ToHex(value);
};

export const COLOR = {
  page: hex("background-secondary"),
  card: hex("background-primary"),
  ink: hex("font-color-primary"),
  muted: hex("font-color-tertiary"),
  inverted: hex("font-color-inverted"),
  line: hex("border-color-medium"),
  night: hex("background-primary-inverted"),
  accent: hex("accent-accent9"),
  accentSolid: hex("accent-solid"),
  accentSolidHover: hex("accent-solid-hover"),
  link: hex("accent-accent11"),
  yellow: hex("color-yellow9"),
  yellowSoft: hex("color-yellow4"),
  skySoft: hex("color-sky4"),
  accentSoft: hex("accent-accent4"),
  orangeSoft: hex("color-orange4"),
  skyNote: hex("color-sky3"),
  accentNote: hex("accent-accent3"),
  orangeNote: hex("color-orange3"),
} as const;

/** `--t-border-radius-*` */
export const RADIUS = { md: 8, lg: 16, xl: 20, pill: 999 } as const;

/** `--t-spacing-N` is N times 4px. */
export const space = (steps: number) => steps * 4;
