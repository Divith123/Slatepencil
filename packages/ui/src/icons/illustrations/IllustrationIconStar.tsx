"use client";

import IllustrationIconStarRaw from "../../assets/icons/illustrations/illustration-star";
import { IllustrationIconWrapper } from "./IllustrationIconWrapper";
import { type IconComponentProps } from "../types/IconComponent";
import { useTheme } from "../../theme";

type IllustrationIconStarProps = Pick<IconComponentProps, "size">;

export const IllustrationIconStar = (props: IllustrationIconStarProps) => {
  const theme = useTheme();
  const size = props.size ?? theme.icon.size.lg;

  return (
    <IllustrationIconWrapper>
      <IllustrationIconStarRaw
        height={size}
        width={size}
        fill={theme.accent.accent3}
        color={theme.accent.accent8}
      />
    </IllustrationIconWrapper>
  );
};
