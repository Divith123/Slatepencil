"use client";

import IconGoogleRaw from "../../assets/icons/brand/google";
import { type IconComponentProps } from "../types/IconComponent";
import { useTheme } from "../../theme";

type IconGoogleProps = Pick<IconComponentProps, "size">;

export const IconGoogle = (props: IconGoogleProps) => {
  const theme = useTheme();
  const size = props.size ?? theme.icon.size.lg;

  return <IconGoogleRaw height={size} width={size} />;
};
