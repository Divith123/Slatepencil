"use client";

import IconBrandGeminiRaw from "../../assets/icons/brand/gemini";
import { type IconComponentProps } from "../types/IconComponent";
import { useTheme } from "../../theme";

type IconBrandGeminiProps = Pick<IconComponentProps, "size">;

export const IconBrandGemini = (props: IconBrandGeminiProps) => {
  const theme = useTheme();
  const size = props.size ?? theme.icon.size.lg;

  return <IconBrandGeminiRaw height={size} width={size} />;
};
