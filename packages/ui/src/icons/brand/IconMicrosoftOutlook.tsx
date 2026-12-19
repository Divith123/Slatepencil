"use client";

import IconMicrosoftOutlookRaw from "../../assets/icons/brand/microsoft-outlook";
import { useTheme } from "../../theme";

interface IconMicrosoftOutlookProps {
  size?: number | string;
}

export const IconMicrosoftOutlook = (props: IconMicrosoftOutlookProps) => {
  const theme = useTheme();
  const size = props.size ?? theme.icon.size.lg;

  return <IconMicrosoftOutlookRaw height={size} width={size} />;
};
