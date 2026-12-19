"use client";

import IconOpenaiRaw from "../../assets/icons/brand/openai";
import { type IconComponentProps } from "../types/IconComponent";
import { useTheme } from "../../theme";

type IconProviderOpenaiProps = Pick<IconComponentProps, "size" | "color">;

export const IconProviderOpenai = (props: IconProviderOpenaiProps) => {
  const theme = useTheme();
  const size = props.size ?? theme.icon.size.lg;

  return <IconOpenaiRaw height={size} width={size} color={props.color ?? "currentColor"} />;
};
