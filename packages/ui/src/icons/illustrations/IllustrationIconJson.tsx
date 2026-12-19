"use client";

import IllustrationIconJsonRaw from "../../assets/icons/illustrations/illustration-json";
import { IllustrationIconWrapper } from "./IllustrationIconWrapper";
import { type IconComponentProps } from "../types/IconComponent";
import { useTheme } from "../../theme";

type IllustrationIconJsonProps = Pick<IconComponentProps, "size">;

export const IllustrationIconJson = (props: IllustrationIconJsonProps) => {
  const theme = useTheme();
  const size = props.size ?? theme.icon.size.lg;
  return (
    <IllustrationIconWrapper>
      <IllustrationIconJsonRaw
        height={size}
        width={size}
        fill={theme.accent.accent3}
        color={theme.accent.accent8}
      />
    </IllustrationIconWrapper>
  );
};
