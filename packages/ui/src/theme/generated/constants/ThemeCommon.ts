// Generated from design-tokens/ by scripts/generate-theme-tokens.ts.
// Do not edit manually. Regenerate with: pnpm --filter @repo/ui run tokens.
import { themeSpacing } from "../themeSpacing";

export const THEME_COMMON = {
  icon: {
    size: {
      sm: 14,
      md: 16,
      lg: 20,
      xl: 24,
    },
  },
  modal: {
    size: {
      sm: {
        width: "300px",
      },
      compact: {
        width: "360px",
      },
      md: {
        width: "400px",
      },
      lg: {
        width: "53%",
      },
      xl: {
        width: "1200px",
        height: "800px",
      },
      fullscreen: {
        width: "calc(100dvw / var(--t-zoom, 1))",
        height: "calc(100dvh / var(--t-zoom, 1))",
      },
    },
  },
  text: {
    lineHeight: {
      body: {
        sm: 1.4,
        md: 1.4,
        lg: 1.4,
      },
      heading: {
        xs: 1.2,
        sm: 1.2,
        md: 1.2,
        lg: 1.2,
        xl: 1.2,
        xxl: 1.2,
        xxxl: 1.2,
        xxxxl: 1.2,
      },
      compact: 1.4,
      solid: 1,
      display: 1.2,
    },
    letterSpacing: {
      tight: "0",
      wide: "0",
      caps: "0",
    },
    paragraphGap: {
      sm: "8px",
      md: "12px",
      lg: "16px",
    },
    iconSizeMedium: 16,
    iconSizeSmall: 14,
    iconStrikeLight: 1.6,
    iconStrikeMedium: 2,
    iconStrikeBold: 2.5,
  },
  tooltip: {
    background: "color(display-p3 0.000 0.000 0.000 / 0.720)",
    color: "color(display-p3 1.000 1.000 1.000)",
    descriptionColor: "color(display-p3 1.000 1.000 1.000 / 0.640)",
  },
  animation: {
    duration: {
      instant: "0ms",
      xxshort: "50ms",
      xshort: "100ms",
      short: "150ms",
      medium: "200ms",
      long: "250ms",
      xlong: "400ms",
      xxlong: "600ms",
      loop: "2s",
      spinner: "1.2s",
      pulse: "800ms",
      shimmer: "1.5s",
    },
    easing: {
      linear: "linear",
      inPractical: "cubic-bezier(0.6, 0, 0.8, 0.6)",
      inoutBold: "cubic-bezier(0.4, 0, 0, 1)",
      outPractical: "cubic-bezier(0.4, 1, 0.6, 1)",
      outBold: "cubic-bezier(0, 0.4, 0, 1)",
    },
  },
  spacingMultiplicator: 4,
  spacing: themeSpacing,
  betweenSiblingsGap: "2px",
  table: {
    horizontalCellMargin: "8px",
    checkboxColumnWidth: "32px",
    horizontalCellPadding: "8px",
  },
  sidePanelWidth: "500px",
  clickableElementBackgroundTransition: "background 0.1s ease",
  lastLayerZIndex: 2147483647,
  buttons: {
    secondaryTextColor: "color(display-p3 0.400 0.616 0.945)",
  },
};
