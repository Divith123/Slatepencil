"use client";

import IllustrationIconPhoneRaw from "../../assets/icons/illustrations/illustration-phone";
import { IllustrationIconWrapper } from "./IllustrationIconWrapper";
import { type IconComponentProps } from "../types/IconComponent";
import { useTheme } from "../../theme";

type IllustrationIconPhoneProps = Pick<IconComponentProps, "size">;

export const IllustrationIconPhone = (props: IllustrationIconPhoneProps) => {
  const theme = useTheme();
  const size = props.size ?? theme.icon.size.lg;

  return (
    <IllustrationIconWrapper>
      <IllustrationIconPhoneRaw
        height={size}
        width={size}
        fill={theme.accent.accent3}
        color={theme.accent.accent8}
      />
    </IllustrationIconWrapper>
  );
};
