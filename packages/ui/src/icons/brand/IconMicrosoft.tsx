"use client";

import IconMicrosoftRaw from "../../assets/icons/brand/microsoft";
import { useTheme } from "../../theme";

interface IconMicrosoftProps {
  size?: number | string;
}

export const IconMicrosoft = (props: IconMicrosoftProps) => {
  const theme = useTheme();
  const size = props.size ?? theme.icon.size.lg;

  return <IconMicrosoftRaw height={size} width={size} />;
};
