"use client";

import IllustrationIconCalendarEventRaw from "../../assets/icons/illustrations/illustration-calendar-event";
import { IllustrationIconWrapper } from "./IllustrationIconWrapper";
import { type IconComponentProps } from "../types/IconComponent";
import { useTheme } from "../../theme";

type IllustrationIconCalendarEventProps = Pick<IconComponentProps, "size">;

export const IllustrationIconCalendarEvent = (props: IllustrationIconCalendarEventProps) => {
  const theme = useTheme();
  const size = props.size ?? theme.icon.size.lg;
  return (
    <IllustrationIconWrapper>
      <IllustrationIconCalendarEventRaw
        fill={theme.accent.accent3}
        color={theme.accent.accent8}
        height={size}
        width={size}
      />
    </IllustrationIconWrapper>
  );
};
