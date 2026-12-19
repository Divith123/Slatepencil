"use client";

import { use } from "react";

import { ButtonGroupContext } from "../ButtonGroup/internal/ButtonGroupContext";
import { isNonEmptyString } from "../../../utilities/guards/guards";

import { Button } from "../Button/Button";
import { Tooltip } from "../../overlays/Tooltip/Tooltip";
import { mergeClassNames } from "../../../utilities/styling/mergeClassNames";

import { iconButtonRecipe } from "./IconButton.classes";
import { type IconButtonProps } from "./types/IconButtonProps";

const styles = iconButtonRecipe();

export const IconButton = ({
  children,
  size = "md",
  shape = "square",
  className,
  tooltip,
  tooltipPlace = "bottom",
  tooltipDelay = 1000,
  tooltipOffset = 5,
  disabled,
  loading,
  ...props
}: IconButtonProps) => {
  const buttonGroup = use(ButtonGroupContext);
  const resolvedSize = buttonGroup?.size ?? size;
  const hasTooltip = isNonEmptyString(tooltip);
  const isDisabled = disabled || loading;
  const button = (
    <Button
      {...props}
      size={size === "xs" ? "sm" : size}
      data-icon-size={resolvedSize}
      data-shape={shape}
      disabled={disabled}
      loading={loading}
      startIcon={<span className={styles.icon}>{children}</span>}
      className={mergeClassNames(styles.button, className)}
    />
  );

  if (!hasTooltip) {
    return button;
  }

  return (
    <Tooltip content={tooltip} delay={tooltipDelay} side={tooltipPlace} sideOffset={tooltipOffset}>
      {isDisabled ? <span className={styles.tooltipAnchor}>{button}</span> : button}
    </Tooltip>
  );
};
