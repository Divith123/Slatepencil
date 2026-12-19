"use client";

import { Button as ButtonPrimitive } from "@base-ui/react/button";
import { useRender } from "@base-ui/react/use-render";
import { clsx } from "clsx";
import { type CSSProperties } from "react";

import { OverflowingTextWithTooltip } from "../../typography/OverflowingTextWithTooltip/OverflowingTextWithTooltip";
import { isDefined } from "../../../utilities/guards/isDefined";

import { chipRecipe } from "./Chip.classes";
import { type ChipProps } from "./types/ChipProps";

const styles = chipRecipe();

export const Chip = ({
  children,
  size = "sm",
  variant = "ghost",
  color = "primary",
  shape = "square",
  weight = "regular",
  disabled = false,
  onClick,
  clickable = isDefined(onClick),
  nativeButton = true,
  startElement,
  endElement,
  endDivider = "none",
  maxWidth,
  tooltipLabel,
  tooltipPlace,
  tooltip = "overflow",
  label = "shown",
  empty = "label",
  emptyLabel = "Untitled",
  className,
  style,
  render,
  ref,
  ...props
}: ChipProps) => {
  const hasContent = isDefined(children) && children !== "" && children !== false;

  return useRender({
    render: isDefined(onClick) ? (
      <ButtonPrimitive render={render} disabled={disabled} nativeButton={nativeButton} />
    ) : (
      render
    ),
    ref,
    state: { size, variant, color, shape, weight, disabled, clickable },
    props: {
      ...props,
      onClick,
      className: clsx(styles.chip, className),
      style: {
        ...(isDefined(maxWidth)
          ? {
              "--tw-chip-max-width": `calc(${maxWidth}px - 2 * var(--tw-chip-padding))`,
            }
          : {}),
        ...style,
      } as CSSProperties,
      children: (
        <>
          {startElement}
          {label === "shown" &&
            (hasContent ? (
              typeof children === "string" ? (
                <OverflowingTextWithTooltip
                  size={size === "md" ? "large" : "small"}
                  text={children}
                  tooltipContent={tooltipLabel}
                  tooltipPlace={tooltipPlace}
                  alwaysShowTooltip={tooltip === "always"}
                />
              ) : (
                <span className={styles.content}>{children}</span>
              )
            ) : (
              empty === "label" && <span className={styles.emptyLabel}>{emptyLabel}</span>
            ))}
          {isDefined(endElement) && endElement !== false && (
            <>
              {endDivider === "line" && <span className={styles.endElementDivider} />}
              {endElement}
            </>
          )}
        </>
      ),
    },
  });
};
