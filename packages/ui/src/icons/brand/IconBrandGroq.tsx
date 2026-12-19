"use client";

import IconBrandGroqRaw from "../../assets/icons/brand/groq";
import { type IconComponentProps } from "../types/IconComponent";
import { useTheme } from "../../theme";

type IconBrandGroqProps = Pick<IconComponentProps, "size">;

export const IconBrandGroq = (props: IconBrandGroqProps) => {
  const theme = useTheme();
  const size = props.size ?? theme.icon.size.lg;

  return <IconBrandGroqRaw height={size} width={size} />;
};
