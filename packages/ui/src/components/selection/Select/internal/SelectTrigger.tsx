"use client";

import { Select as SelectPrimitive } from "@base-ui/react/select";
import { clsx } from "clsx";

import { IconChevronDown } from "../../../../icons";
import { inputRecipe } from "../../../inputs/Input/Input.classes";
import { mergeClassNames } from "../../../../utilities/styling/mergeClassNames";

import { selectRecipe } from "../Select.classes";
import { type SelectTriggerProps } from "../types/SelectTriggerProps";

const styles = selectRecipe();

const inputStyles = inputRecipe();

export const SelectTrigger = ({
  size = "md",
  className,
  children,
  ...props
}: SelectTriggerProps) => (
  <SelectPrimitive.Trigger
    {...props}
    className={mergeClassNames(
      clsx(inputStyles.input, inputStyles[size], styles.trigger),
      className,
    )}
  >
    {children}
    <SelectPrimitive.Icon className={styles.icon}>
      <IconChevronDown />
    </SelectPrimitive.Icon>
  </SelectPrimitive.Trigger>
);
