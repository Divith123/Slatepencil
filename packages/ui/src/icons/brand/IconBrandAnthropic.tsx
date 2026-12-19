"use client";

import IconAnthropicRaw from "../../assets/icons/brand/anthropic";
import { type IconComponentProps } from "../types/IconComponent";
import { useTheme } from "../../theme";

type IconBrandAnthropicProps = Pick<IconComponentProps, "size">;

export const IconBrandAnthropic = (props: IconBrandAnthropicProps) => {
  const theme = useTheme();
  const size = props.size ?? theme.icon.size.lg;

  return <IconAnthropicRaw height={size} width={size} />;
};
