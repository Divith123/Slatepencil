"use client";

import { Checkbox as CheckboxPrimitive } from "@base-ui/react/checkbox";
import { clsx } from "clsx";

import { mergeClassNames } from "../../../utilities/styling/mergeClassNames";

import { checkboxRecipe } from "./Checkbox.classes";
import { CheckboxCheckMark, CheckboxMinusMark } from "./internal/CheckboxMarks";
import { type CheckboxProps } from "./types/CheckboxProps";

const styles = checkboxRecipe();

export const Checkbox = ({
  size = "sm",
  variant = "solid",
  shape = "square",
  color = "accent",
  hoverable = true,
  className,
  children,
  ...props
}: CheckboxProps) => (
  <CheckboxPrimitive.Root
    {...props}
    className={mergeClassNames(
      clsx(
        styles.root,
        styles[size],
        styles[variant],
        styles[shape],
        styles[color],
        hoverable && styles.hoverable,
      ),
      className,
    )}
  >
    <span className={styles.box}>
      <CheckboxPrimitive.Indicator className={styles.indicator}>
        <CheckboxCheckMark className={styles.check} />
        <CheckboxMinusMark className={styles.minus} />
      </CheckboxPrimitive.Indicator>
    </span>
    {children}
  </CheckboxPrimitive.Root>
);
