import { Children } from "react";
import { Text as NativeText, type TextProps } from "react-native";

import { usePalette } from "@/theme/use-palette";
import { face, metrics, type FontWeight } from "@/theme/type";

const VARIANTS = {
  display: { ...metrics("display"), weight: "bold" },
  metric: { ...metrics("numeric"), weight: "medium" },
  title: { ...metrics("h4"), weight: "semibold" },
  heading: { ...metrics("h6"), weight: "semibold" },
  body: { ...metrics("body"), weight: "regular" },
  caption: { ...metrics("caption"), weight: "regular" },
} as const;

type Variant = keyof typeof VARIANTS;
type Tone = "primary" | "secondary" | "tertiary" | "accent" | "onAccent";

type Props = TextProps & { weight?: FontWeight; variant?: Variant; tone?: Tone };

const TONE_KEY = {
  primary: "ink",
  secondary: "inkSecondary",
  tertiary: "inkTertiary",
  accent: "accent",
  onAccent: "onAccent",
} as const;

/** The only way to set text: a variant (size, line, weight), a tone (colour) and an optional weight. */
export function Text({
  weight,
  variant = "body",
  tone = "primary",
  style,
  children,
  ...props
}: Props) {
  const palette = usePalette();
  const { weight: usual, ...step } = VARIANTS[variant];
  const sample =
    typeof children === "string"
      ? children
      : Children.toArray(children)
          .filter((child) => typeof child === "string")
          .join("");

  return (
    <NativeText
      {...props}
      style={[
        {
          ...step,
          ...face(weight ?? usual, sample),
          ...(variant === "metric" && { fontVariant: ["tabular-nums" as const] }),
          color: palette[TONE_KEY[tone]],
        },
        style,
      ]}
    >
      {children}
    </NativeText>
  );
}
