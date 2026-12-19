"use client";

import IconBrandMistralRaw from "../../assets/icons/brand/mistral";
import { type IconComponentProps } from "../types/IconComponent";
import { useTheme } from "../../theme";

type IconBrandMistralProps = Pick<IconComponentProps, "size">;

export const IconBrandMistral = (props: IconBrandMistralProps) => {
  const theme = useTheme();
  const size = props.size ?? theme.icon.size.lg;

  return <IconBrandMistralRaw height={size} width={size} />;
};
