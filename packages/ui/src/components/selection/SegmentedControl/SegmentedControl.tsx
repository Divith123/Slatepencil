"use client";

import { Radio as RadioPrimitive } from "@base-ui/react/radio";
import { RadioGroup as RadioGroupPrimitive } from "@base-ui/react/radio-group";
import { clsx } from "clsx";

import { isRenderableSlot } from "../../../utilities/guards/isRenderableSlot";
import { mergeClassNames } from "../../../utilities/styling/mergeClassNames";

import { segmentedControlRecipe } from "./SegmentedControl.classes";
import { type SegmentedControlProps } from "./types/SegmentedControlProps";

const styles = segmentedControlRecipe();

export const SegmentedControl = <TValue extends string>({
  className,
  itemWidth = "equal",
  options,
  ...props
}: SegmentedControlProps<TValue>) => (
  <RadioGroupPrimitive
    {...props}
    className={mergeClassNames(styles.container, className)}
    data-item-width={itemWidth}
  >
    {options.map(({ "aria-label": ariaLabel, disabled, label, startIcon, value }) => (
      <RadioPrimitive.Root
        key={value}
        value={value}
        disabled={disabled}
        aria-label={ariaLabel}
        className={clsx(styles.item, !isRenderableSlot(label) && styles.iconOnly)}
      >
        {isRenderableSlot(startIcon) && (
          <span className={styles.icon} aria-hidden>
            {startIcon}
          </span>
        )}
        {isRenderableSlot(label) && <span className={styles.label}>{label}</span>}
      </RadioPrimitive.Root>
    ))}
  </RadioGroupPrimitive>
);
