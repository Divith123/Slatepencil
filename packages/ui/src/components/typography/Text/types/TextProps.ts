import { type useRender } from "@base-ui/react/use-render";

type TextTruncationProps =
  | {
      /**
       * `ellipsis` truncates overflowing text on one line. Cannot be combined
       * with `lineClamp`.
       */
      overflow?: "wrap" | "ellipsis";
      lineClamp?: never;
    }
  | {
      overflow?: never;
      /**
       * Maximum number of lines before the text is truncated with an ellipsis.
       * Cannot be combined with `overflow`.
       */
      lineClamp?: number;
    };

export type TextSize = "xxs" | "xs" | "sm" | "md" | "lg" | "xl" | "xxl";

export type TextColor =
  | "primary"
  | "secondary"
  | "tertiary"
  | "light"
  | "extra-light"
  | "inverted"
  | "danger"
  | "accent"
  | "success"
  | "warning";

export type TextWeight = "regular" | "medium" | "semi-bold";

export type TextProps = Omit<useRender.ComponentProps<"div">, "color"> &
  TextTruncationProps & {
    /** Type scale step (`--t-font-size-*`). Inherits from the parent when omitted. */
    size?: TextSize;
    /** Text colour token. Inherits from the parent when omitted. */
    color?: TextColor;
    /** Font weight token (`--t-font-weight-*`). Inherits from the parent when omitted. */
    weight?: TextWeight;
    /** `caps` sets small capitals with open tracking: the label above a section title. */
    textCase?: "normal" | "caps";
  };
