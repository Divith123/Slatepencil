"use client";

import IllustrationIconCalendarTimeRaw from "../../assets/icons/illustrations/illustration-calendar-time";
import { IllustrationIconWrapper } from "./IllustrationIconWrapper";
import { type IconComponentProps } from "../types/IconComponent";
import { useTheme } from "../../theme";

type IllustrationIconCalendarTimeProps = Pick<IconComponentProps, "size">;

export const IllustrationIconCalendarTime = (props: IllustrationIconCalendarTimeProps) => {
  const theme = useTheme();
  const size = props.size ?? theme.icon.size.lg;
  return (
    <IllustrationIconWrapper>
      <IllustrationIconCalendarTimeRaw
        height={size}
        width={size}
        fill={theme.accent.accent3}
        color={theme.accent.accent8}
      />
    </IllustrationIconWrapper>
  );
};
