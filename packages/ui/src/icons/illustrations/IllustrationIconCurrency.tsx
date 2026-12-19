"use client";

import IllustrationIconCurrencyRaw from "../../assets/icons/illustrations/illustration-currency";
import { IllustrationIconWrapper } from "./IllustrationIconWrapper";
import { type IconComponentProps } from "../types/IconComponent";
import { useTheme } from "../../theme";

type IllustrationIconCurrencyProps = Pick<IconComponentProps, "size">;

export const IllustrationIconCurrency = (props: IllustrationIconCurrencyProps) => {
  const theme = useTheme();
  const size = props.size ?? theme.icon.size.lg;
  return (
    <IllustrationIconWrapper>
      <IllustrationIconCurrencyRaw
        height={size}
        width={size}
        fill={theme.accent.accent3}
        color={theme.accent.accent8}
      />
    </IllustrationIconWrapper>
  );
};
