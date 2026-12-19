import { token } from "../../token";

/** The page grid: compact below the `lg` breakpoint (1024px), wide from it. */
export const GRID_TOKENS = {
  gutter: {
    compact: token("12px"),
    wide: token("16px"),
  },
  margin: {
    compact: token("16px"),
    wide: token("32px"),
  },
};
