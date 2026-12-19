"use client";

import { type ComponentType, type CSSProperties } from "react";

import { type IconComponent, type IconComponentProps } from "../types/IconComponent";

type IconSource = ComponentType<{
  size?: number | string;
  color?: string;
  className?: string;
  style?: CSSProperties;
  "aria-hidden"?: boolean | "true" | "false";
}>;

const IconAdapter = ({
  icon: Base,
  size,
  color,
  className,
  style,
  "aria-hidden": ariaHidden,
}: IconComponentProps & { icon: IconSource }) => {
  // Theme sizes are CSS variables holding a bare number, which an SVG width attribute cannot read.
  const isCssVariable = typeof size === "string" && size.startsWith("var(");
  const variableSize = isCssVariable ? `calc(${size} * 1px)` : undefined;

  return (
    <Base
      size={isCssVariable ? undefined : size}
      color={color}
      className={className}
      style={isCssVariable ? { width: variableSize, height: variableSize, ...style } : style}
      aria-hidden={ariaHidden}
    />
  );
};

/** Adapts an icon-library component to the icon props the design system uses. */
export const createSlatepencilIcon = (Base: IconSource, displayName: string): IconComponent => {
  const SlatepencilIcon: IconComponent = (props) => <IconAdapter {...props} icon={Base} />;
  SlatepencilIcon.displayName = displayName;

  return SlatepencilIcon;
};
