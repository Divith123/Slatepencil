import { ACCENT_TOKENS } from "./color/accent";
import { ANIMATION_TOKENS } from "./foundations/effects/animation";
import { AVATAR_TOKENS } from "./components/elements/avatar";
import { BACKGROUND_TOKENS } from "./color/background";
import { BLUR_TOKENS } from "./foundations/effects/blur";
import { BORDER_TOKENS } from "./foundations/geometry/border";
import { BOX_SHADOW_TOKENS } from "./foundations/effects/boxShadow";
import { BUTTONS_TOKENS } from "./components/elements/buttons";
import { CHART_TOKENS } from "./color/chart";
import { CODE_TOKENS } from "./components/elements/code";
import { COLOR_TOKENS } from "./color";
import { ELEVATION_TOKENS } from "./foundations/effects/elevation";
import { FONT_TOKENS } from "./foundations/typography/font";
import { GRAY_SCALE_TOKENS } from "./color/grayScale";
import { GRID_TOKENS } from "./foundations/geometry/grid";
import { ICON_TOKENS } from "./foundations/geometry/icon";
import { ILLUSTRATION_ICON_TOKENS } from "./components/elements/illustrationIcon";
import { LINK_TOKENS } from "./color/link";
import { MARKETING_TOKENS } from "./components/elements/marketing";
import { MODAL_TOKENS } from "./components/surfaces/modal";
import { OPACITY_TOKENS } from "./foundations/effects/opacity";
import { SHELL_TOKENS } from "./components/surfaces/shell";
import { SIZE_TOKENS } from "./foundations/geometry/size";
import { SNACK_BAR_TOKENS } from "./components/surfaces/snackBar";
import { SPACING_TOKENS } from "./foundations/geometry/spacing";
import { TABLE_TOKENS } from "./components/surfaces/table";
import { TAG_TOKENS } from "./components/elements/tag";
import { TEXT_TOKENS } from "./foundations/typography/text";
import { token } from "./token";
import { TOOLTIP_TOKENS } from "./components/surfaces/tooltip";
import { type DesignTokenNode } from "./types/DesignTokenNode";

export const DESIGN_TOKENS: DesignTokenNode = {
  icon: ICON_TOKENS,
  modal: MODAL_TOKENS,
  text: TEXT_TOKENS,
  tooltip: TOOLTIP_TOKENS,
  animation: ANIMATION_TOKENS,
  avatar: AVATAR_TOKENS,
  spacingMultiplicator: token("4", { unit: "number" }),
  spacing: SPACING_TOKENS,
  betweenSiblingsGap: token("2px"),
  table: TABLE_TOKENS,
  sidePanelWidth: token("500px"),
  shell: SHELL_TOKENS,
  clickableElementBackgroundTransition: token("background 0.1s ease"),
  lastLayerZIndex: token("2147483647", { unit: "number" }),
  buttons: BUTTONS_TOKENS,
  accent: ACCENT_TOKENS,
  background: BACKGROUND_TOKENS,
  blur: BLUR_TOKENS,
  border: BORDER_TOKENS,
  boxShadow: BOX_SHADOW_TOKENS,
  elevation: ELEVATION_TOKENS,
  font: FONT_TOKENS,
  link: LINK_TOKENS,
  chart: CHART_TOKENS,
  size: SIZE_TOKENS,
  opacity: OPACITY_TOKENS,
  grid: GRID_TOKENS,
  name: token({ light: "light", dark: "dark" }),
  snackBar: SNACK_BAR_TOKENS,
  tag: TAG_TOKENS,
  code: CODE_TOKENS,
  IllustrationIcon: ILLUSTRATION_ICON_TOKENS,
  grayScale: GRAY_SCALE_TOKENS,
  color: COLOR_TOKENS,
  marketing: MARKETING_TOKENS,
};
