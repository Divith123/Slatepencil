"use client";

import IllustrationIconManyToManyRaw from "../../assets/icons/illustrations/illustration-many-to-many";
import { IllustrationIconWrapper } from "./IllustrationIconWrapper";
import { type IconComponentProps } from "../types/IconComponent";
import { useTheme } from "../../theme";

type IllustrationIconManyToManyProps = Pick<IconComponentProps, "size">;

export const IllustrationIconManyToMany = (props: IllustrationIconManyToManyProps) => {
  const theme = useTheme();
  const size = props.size ?? theme.icon.size.lg;
  return (
    <IllustrationIconWrapper>
      <IllustrationIconManyToManyRaw
        height={size}
        width={size}
        fill={theme.accent.accent3}
        color={theme.accent.accent8}
      />
    </IllustrationIconWrapper>
  );
};
