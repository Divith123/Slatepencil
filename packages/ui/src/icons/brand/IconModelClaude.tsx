"use client";

import IconModelClaudeRaw from "../../assets/icons/brand/claude";
import { type IconComponentProps } from "../types/IconComponent";
import { useTheme } from "../../theme";

type IconModelClaudeProps = Pick<IconComponentProps, "size">;

export const IconModelClaude = (props: IconModelClaudeProps) => {
  const theme = useTheme();
  const size = props.size ?? theme.icon.size.lg;

  return <IconModelClaudeRaw height={size} width={size} />;
};
