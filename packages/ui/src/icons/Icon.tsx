"use client";

import { useIcons } from "./hooks/useIcons";
import { type IconComponentProps } from "./types/IconComponent";

export type IconProps = IconComponentProps & {
  name: string;
};

export const Icon = ({
  name,
  className,
  style,
  size,
  color,
  "aria-hidden": ariaHidden,
}: IconProps) => {
  const { getIcon } = useIcons();

  const ResolvedIcon = getIcon(name);

  return (
    <ResolvedIcon
      className={className}
      style={style}
      size={size}
      color={color}
      aria-hidden={ariaHidden}
    />
  );
};
