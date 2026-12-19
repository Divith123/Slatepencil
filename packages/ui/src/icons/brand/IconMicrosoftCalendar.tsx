"use client";

import IconMicrosoftCalendarRaw from "../../assets/icons/brand/microsoft-calendar";
import { useTheme } from "../../theme";

interface IconMicrosoftCalendarProps {
  size?: number | string;
}

export const IconMicrosoftCalendar = (props: IconMicrosoftCalendarProps) => {
  const theme = useTheme();
  const size = props.size ?? theme.icon.size.lg;

  return <IconMicrosoftCalendarRaw height={size} width={size} />;
};
