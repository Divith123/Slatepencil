"use client";

import IllustrationIconOneToOneRaw from "../../assets/icons/illustrations/illustration-one-to-one";
import { IllustrationIconWrapper } from "./IllustrationIconWrapper";
import { type IconComponentProps } from "../types/IconComponent";
import { useTheme } from "../../theme";

type IllustrationIconOneToOneProps = Pick<IconComponentProps, "size">;

export const IllustrationIconOneToOne = (props: IllustrationIconOneToOneProps) => {
  const theme = useTheme();
  const size = props.size ?? theme.icon.size.lg;
  return (
    <IllustrationIconWrapper>
      <IllustrationIconOneToOneRaw
        height={size}
        width={size}
        fill={theme.accent.accent3}
        color={theme.accent.accent8}
      />
    </IllustrationIconWrapper>
  );
};
