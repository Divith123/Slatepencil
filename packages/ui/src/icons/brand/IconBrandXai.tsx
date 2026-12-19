"use client";

import IconBrandXaiRaw from "../../assets/icons/brand/xai";
import { type IconComponentProps } from "../types/IconComponent";
import { useTheme } from "../../theme";

type IconBrandXaiProps = Pick<IconComponentProps, "size" | "color">;

export const IconBrandXai = (props: IconBrandXaiProps) => {
  const theme = useTheme();
  const size = props.size ?? theme.icon.size.lg;

  return <IconBrandXaiRaw height={size} width={size} color={props.color ?? "currentColor"} />;
};
