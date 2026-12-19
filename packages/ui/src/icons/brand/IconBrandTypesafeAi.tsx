"use client";

import IconBrandTypesafeAiRaw from "../../assets/icons/brand/typesafe-ai";
import { type IconComponentProps } from "../types/IconComponent";
import { useTheme } from "../../theme";

type IconBrandTypesafeAiProps = Pick<IconComponentProps, "size" | "color">;

export const IconBrandTypesafeAi = (props: IconBrandTypesafeAiProps) => {
  const theme = useTheme();
  const size = props.size ?? theme.icon.size.lg;

  return (
    <IconBrandTypesafeAiRaw height={size} width={size} color={props.color ?? "currentColor"} />
  );
};
