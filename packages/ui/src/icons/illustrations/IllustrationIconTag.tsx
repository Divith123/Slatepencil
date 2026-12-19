"use client";

import IllustrationIconTagRaw from "../../assets/icons/illustrations/illustration-tag";
import { IllustrationIconWrapper } from "./IllustrationIconWrapper";
import { type IconComponentProps } from "../types/IconComponent";
import { useTheme } from "../../theme";

type IllustrationIconTagProps = Pick<IconComponentProps, "size">;

export const IllustrationIconTag = (props: IllustrationIconTagProps) => {
  const theme = useTheme();
  const size = props.size ?? theme.icon.size.lg;
  return (
    <IllustrationIconWrapper>
      <IllustrationIconTagRaw
        height={size}
        width={size}
        fill={theme.accent.accent3}
        color={theme.accent.accent8}
      />
    </IllustrationIconWrapper>
  );
};
