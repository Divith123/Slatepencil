import { ACCENT_TOKENS } from "../../color/accent";
import { BACKGROUND_TOKENS } from "../../color/background";
import { BORDER_TOKENS } from "../../foundations/geometry/border";
import { FONT_TOKENS } from "../../foundations/typography/font";
import { token } from "../../token";

/*
 * The app shell is three surfaces, one step of the foundation ladder apart, with a faint 1px line
 * (`border.color.light`) at each edge: the icon rail is the deepest, the module panel one step up, the page on top. In
 * dark the panel sits raised above the page so the rail still reads as the deepest column.
 *
 *            rail                    panel                     page
 *   light    background.tertiary     background.secondary      background.primary
 *   dark     background.secondary    background.quaternary     background.primary
 *
 * Every value is a reference to a foundation token: the shell names roles, never colours.
 */
const surface = (light: { light: string }, dark: { dark: string }) =>
  token({ light: light.light, dark: dark.dark });

export const SHELL_TOKENS = {
  textPrimary: FONT_TOKENS.color.primary,
  text: FONT_TOKENS.color.primary,
  icon: FONT_TOKENS.color.secondary,
  textActive: FONT_TOKENS.color.primary,
  selectedText: ACCENT_TOKENS.accent11,
  selectedIcon: ACCENT_TOKENS.accent11,
  textMuted: FONT_TOKENS.color.tertiary,
  textDisabled: FONT_TOKENS.color.extraLight,

  railBackground: surface(BACKGROUND_TOKENS.tertiary, BACKGROUND_TOKENS.secondary),
  railText: FONT_TOKENS.color.primary,
  railIcon: FONT_TOKENS.color.secondary,
  railTextDisabled: FONT_TOKENS.color.extraLight,
  railHoverBackground: BACKGROUND_TOKENS.invertedPrimary,
  railBorder: BORDER_TOKENS.color.light,
  railSelectedBackground: ACCENT_TOKENS.solid,
  railSelectedForeground: FONT_TOKENS.color.inverted,
  railSelectedBorder: ACCENT_TOKENS.solid,

  panelBackground: surface(BACKGROUND_TOKENS.secondary, BACKGROUND_TOKENS.quaternary),
  panelBorder: BORDER_TOKENS.color.light,

  sidePanelBackground: BACKGROUND_TOKENS.primary,
  bodyBackground: BACKGROUND_TOKENS.primary,

  selectedBackground: BACKGROUND_TOKENS.selected.rest,
  hoverBackground: BACKGROUND_TOKENS.invertedPrimary,
  pressedBackground: BACKGROUND_TOKENS.invertedSecondary,
  focusRing: ACCENT_TOKENS.accent9,
  accentText: ACCENT_TOKENS.accent11,
  badgeBackground: BACKGROUND_TOKENS.selected.rest,
  badgeText: ACCENT_TOKENS.accent11,
  border: BORDER_TOKENS.color.light,
  edgeShadow: token({
    light: "-6px 0 16px 0 color(display-p3 0.118 0.122 0.129 / 0.161)",
    dark: "-6px 0 16px 0 color(display-p3 0.004 0.016 0.016 / 0.561)",
  }),
};
