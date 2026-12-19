"use client";

import IconGoogleCalendarRaw from "../../assets/icons/brand/google-calendar";
import { type IconComponentProps } from "../types/IconComponent";
import { useTheme } from "../../theme";

type IconGoogleCalendarProps = Pick<IconComponentProps, "size">;

export const IconGoogleCalendar = (props: IconGoogleCalendarProps) => {
  const theme = useTheme();
  const size = props.size ?? theme.icon.size.lg;

  return <IconGoogleCalendarRaw height={size} width={size} />;
};
