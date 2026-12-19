"use client";

import IllustrationIconOneToManyRaw from "../../assets/icons/illustrations/illustration-one-to-many";
import { IllustrationIconWrapper } from "./IllustrationIconWrapper";
import { type IconComponentProps } from "../types/IconComponent";
import { useTheme } from "../../theme";

type IllustrationIconOneToManyProps = Pick<IconComponentProps, "size">;

export const IllustrationIconOneToMany = (props: IllustrationIconOneToManyProps) => {
  const theme = useTheme();
  const size = props.size ?? theme.icon.size.lg;
  return (
    <IllustrationIconWrapper>
      <IllustrationIconOneToManyRaw
        height={size}
        width={size}
        fill={theme.accent.accent3}
        color={theme.accent.accent8}
      />
    </IllustrationIconWrapper>
  );
};
