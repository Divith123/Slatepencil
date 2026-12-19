import { describe, expect, test } from "vitest";
import { displayP3ToHex } from "../utilities/color/utils/displayP3ToHex";

import { ACCENT_TOKENS } from "../../design-tokens/color/accent";
import { BACKGROUND_TOKENS } from "../../design-tokens/color/background";
import { CHART_TOKENS } from "../../design-tokens/color/chart";
import { LINK_TOKENS } from "../../design-tokens/color/link";
import { CODE_TOKENS } from "../../design-tokens/components/elements/code";
import { SHELL_TOKENS } from "../../design-tokens/components/surfaces/shell";
import { BORDER_TOKENS } from "../../design-tokens/foundations/geometry/border";
import { BOX_SHADOW_TOKENS } from "../../design-tokens/foundations/effects/boxShadow";
import { ELEVATION_TOKENS } from "../../design-tokens/foundations/effects/elevation";
import { FONT_TOKENS } from "../../design-tokens/foundations/typography/font";
import { SIZE_TOKENS } from "../../design-tokens/foundations/geometry/size";
import { TEXT_TOKENS } from "../../design-tokens/foundations/typography/text";

const toLinear = (channel: number) =>
  channel <= 0.04045 ? channel / 12.92 : ((channel + 0.055) / 1.055) ** 2.4;

const toHex = (value: string) => (value.startsWith("#") ? value : displayP3ToHex(value));

const luminanceOfHex = (hex: string) => {
  const value = Number.parseInt(hex.slice(1), 16);
  const [r, g, b] = [(value >> 16) & 255, (value >> 8) & 255, value & 255].map(
    (channel) => channel / 255,
  );
  return 0.2126 * toLinear(r) + 0.7152 * toLinear(g) + 0.0722 * toLinear(b);
};

const luminance = (value: string) => luminanceOfHex(toHex(value));

const contrast = (a: string, b: string) => {
  const [hi, lo] = [luminance(a), luminance(b)].toSorted((x, y) => y - x);
  return (hi + 0.05) / (lo + 0.05);
};

const px = (rem: string) => Number.parseFloat(rem) * 16;

describe("foundation migration — typography", () => {
  test("font sizes are rem on the browser's 16px base and land on the scale", () => {
    const sizes = Object.fromEntries(
      Object.entries(FONT_TOKENS.size).map(([k, v]) => [k, px(v.light)]),
    );
    expect(sizes).toEqual({
      xxs: 10,
      xs: 12,
      sm: 14,
      md: 15,
      lg: 17,
      headingSm: 18,
      xl: 20,
      xxl: 22,
      xxxl: 26,
      xxxxl: 32,
      display: 32,
      displayLg: 40,
      displayXl: 48,
      hero: 48,
    });
    for (const value of Object.values(FONT_TOKENS.size)) expect(value.light).toMatch(/rem$/);
  });

  test("unitless line heights scale with the font size", () => {
    const { body, heading, display } = TEXT_TOKENS.lineHeight;
    expect(Object.values(body).map(({ light }) => light)).toEqual(["1.4", "1.4", "1.4"]);
    expect(Object.values(heading).every(({ light }) => light === "1.2")).toBe(true);
    expect(display.light).toBe("1.2");
  });

  test("the heading scale has steps", () => {
    expect(FONT_TOKENS.size.xxxl).toBeDefined();
    expect(FONT_TOKENS.size["xxxxl"]).toBeDefined();
    expect(FONT_TOKENS.size.display).toBeDefined();
  });
});

describe("foundation migration — colour", () => {
  test("the brand scale runs light to deep in light", () => {
    expect(luminance(ACCENT_TOKENS.accent1.light)).toBeGreaterThan(
      luminance(ACCENT_TOKENS.accent5.light),
    );
    expect(luminance(ACCENT_TOKENS.accent5.light)).toBeGreaterThan(
      luminance(ACCENT_TOKENS.accent9.light),
    );
    expect(luminance(ACCENT_TOKENS.accent9.light)).toBeGreaterThan(
      luminance(ACCENT_TOKENS.accent12.light),
    );
  });

  test("font colour tiers are readable", () => {
    const white = "color(display-p3 1 1 1)";
    expect(contrast(FONT_TOKENS.color.primary.light, white)).toBeGreaterThanOrEqual(7);
    expect(contrast(FONT_TOKENS.color.secondary.light, white)).toBeGreaterThanOrEqual(4.5);
    expect(contrast(FONT_TOKENS.color.tertiary.light, white)).toBeGreaterThanOrEqual(3);
    expect(
      contrast(FONT_TOKENS.color.primary.dark, "color(display-p3 0.122 0.122 0.129)"),
    ).toBeGreaterThanOrEqual(7);
  });

  test("background and border exist for every semantic role", () => {
    for (const role of ["danger", "warning", "success", "information", "discovery"] as const) {
      expect(FONT_TOKENS.color[role]).toBeDefined();
      expect(BORDER_TOKENS.color[role]).toBeDefined();
    }
    expect(BACKGROUND_TOKENS.primary.light).toBe("color(display-p3 1.000 1.000 1.000)");
    expect(BACKGROUND_TOKENS.primary.dark).toBe("color(display-p3 0.122 0.122 0.129)");
  });

  test("link tokens exist with proper roles", () => {
    expect(LINK_TOKENS.color.light).toBeDefined();
    expect(LINK_TOKENS.color.dark).toBeDefined();
    expect(LINK_TOKENS.pressed.light).toBeDefined();
    expect(LINK_TOKENS.visited.light).toBeDefined();
    expect(LINK_TOKENS.danger).toBeDefined();
  });

  test("chart tokens have brand, neutral and categorical steps", () => {
    expect(CHART_TOKENS.brand.light).toBeDefined();
    expect(CHART_TOKENS.neutral.light).toBeDefined();
    for (let i = 1; i <= 8; i++) {
      expect(
        CHART_TOKENS.categorical[String(i) as keyof typeof CHART_TOKENS.categorical],
      ).toBeDefined();
    }
  });

  test("code tokens have text roles", () => {
    expect(CODE_TOKENS.text).toBeDefined();
    expect(CODE_TOKENS.text.gray).toBeDefined();
    expect(CODE_TOKENS.font).toBeDefined();
  });

  test("shell surfaces follow the foundation ladder", () => {
    expect(SHELL_TOKENS.railBackground.light).toBeDefined();
    expect(SHELL_TOKENS.panelBackground.light).toBeDefined();
    expect(SHELL_TOKENS.bodyBackground.light).toBeDefined();
    expect(SHELL_TOKENS.selectedBackground.light).toBeDefined();
    // Rail is sunken (#F8F8F8) below the panel's page surface (#FFFFFF)
    expect(luminance(SHELL_TOKENS.railBackground.light)).toBeLessThan(
      luminance(SHELL_TOKENS.panelBackground.light),
    );
    // Rail is darker than panel in dark (#18191A vs #1F1F21)
    expect(luminance(SHELL_TOKENS.railBackground.dark)).toBeLessThan(
      luminance(SHELL_TOKENS.panelBackground.dark),
    );
  });

  test("navigation text is readable on the panel", () => {
    const panelLight = SHELL_TOKENS.panelBackground.light;
    const panelDark = SHELL_TOKENS.panelBackground.dark;
    // Light: dark text on white panel
    expect(contrast(SHELL_TOKENS.text.light, panelLight)).toBeGreaterThanOrEqual(4.5);
    expect(contrast(SHELL_TOKENS.textActive.light, panelLight)).toBeGreaterThanOrEqual(4.5);
    // Dark: light text on dark panel
    expect(contrast(SHELL_TOKENS.text.dark, panelDark)).toBeGreaterThanOrEqual(4.5);
    expect(contrast(SHELL_TOKENS.textActive.dark, panelDark)).toBeGreaterThanOrEqual(4.5);
    // Selected text (brand blue)
    expect(contrast(SHELL_TOKENS.selectedText.light, panelLight)).toBeGreaterThanOrEqual(3);
    expect(contrast(SHELL_TOKENS.selectedText.dark, panelDark)).toBeGreaterThanOrEqual(3);
  });

  test("elevation surfaces have shadows where expected", () => {
    expect(ELEVATION_TOKENS.surface.raised.light).toBeDefined();
    expect(ELEVATION_TOKENS.surface.raised.dark).toBeDefined();
    expect(ELEVATION_TOKENS.shadow.raised.light).toBeDefined();
    expect(ELEVATION_TOKENS.shadow.raised.dark).toBeDefined();
  });

  test("box shadows are multi-value stacks", () => {
    expect(BOX_SHADOW_TOKENS.light.light).toContain("0px");
    expect(BOX_SHADOW_TOKENS.strong.light).toContain("0px");
  });
});

describe("foundation migration — size", () => {
  test("size tokens are defined", () => {
    expect(SIZE_TOKENS).toBeDefined();
    for (const value of Object.values(SIZE_TOKENS)) {
      expect(value).toBeDefined();
    }
  });
});

describe("foundation migration — structure", () => {
  test("no token uses the old grape or wine brand", () => {
    const serialized = JSON.stringify({
      accent: ACCENT_TOKENS,
      shell: SHELL_TOKENS,
    });
    // Old brand hex values should not appear
    expect(serialized).not.toContain("#39055C");
    expect(serialized).not.toContain("#97144D");
    expect(serialized).not.toContain("#440769");
  });

  test("the accent scale uses display-p3 format", () => {
    for (const key of ["accent1", "accent5", "accent9", "accent11", "solid"] as const) {
      const value = ACCENT_TOKENS[key].light;
      expect(value.startsWith("color(display-p3 ")).toBe(true);
    }
  });

  test("background and shell use display-p3 format", () => {
    expect(BACKGROUND_TOKENS.primary.light.startsWith("color(display-p3 ")).toBe(true);
    expect(SHELL_TOKENS.panelBackground.light.startsWith("color(display-p3 ")).toBe(true);
    expect(SHELL_TOKENS.railBackground.light.startsWith("color(display-p3 ")).toBe(true);
  });
});
