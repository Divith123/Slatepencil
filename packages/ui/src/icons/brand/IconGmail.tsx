"use client";

import IconGmailRaw from "../../assets/icons/brand/gmail";
import { type IconComponentProps } from "../types/IconComponent";
import { useTheme } from "../../theme";

type IconGmailProps = Pick<IconComponentProps, "size">;

export const IconGmail = (props: IconGmailProps) => {
  const theme = useTheme();
  const size = props.size ?? theme.icon.size.lg;

  return <IconGmailRaw height={size} width={size} />;
};
