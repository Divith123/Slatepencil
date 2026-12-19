import { token } from "../../token";
import { typography, type TypeRole } from "../metrics";

const leading = (role: TypeRole) => token(String(typography[role].leading), { unit: "number" });

export const TEXT_TOKENS = {
  lineHeight: {
    body: {
      sm: leading("bodySmall"),
      md: leading("body"),
      lg: leading("bodyLarge"),
    },
    heading: {
      xs: leading("h6"),
      sm: leading("h6"),
      md: leading("h6"),
      lg: leading("h6"),
      xl: leading("h5"),
      xxl: leading("h4"),
      xxxl: leading("h3"),
      xxxxl: leading("h2"),
    },
    compact: leading("overline"),
    solid: token("1", { unit: "number" }),
    display: leading("display"),
  },
  letterSpacing: {
    tight: token("0"),
    wide: token("0"),
    caps: token("0"),
  },
  paragraphGap: {
    sm: token("8px"),
    md: token("12px"),
    lg: token("16px"),
  },
  iconSizeMedium: token("16", { unit: "number" }),
  iconSizeSmall: token("14", { unit: "number" }),
  iconStrikeLight: token("1.6", { unit: "number" }),
  iconStrikeMedium: token("2", { unit: "number" }),
  iconStrikeBold: token("2.5", { unit: "number" }),
};
