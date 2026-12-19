"use client";

import { Button } from "../Button/Button";
import { mergeClassNames } from "../../../utilities/styling/mergeClassNames";

import { lightButtonRecipe } from "./LightButton.classes";
import { type LightButtonProps } from "./types/LightButtonProps";

const styles = lightButtonRecipe();

export const LightButton = ({
  className,
  emphasis = "standard",
  size = "sm",
  variant = "ghost",
  ...props
}: LightButtonProps) => (
  <Button
    {...props}
    size={size}
    variant={variant}
    data-emphasis={emphasis}
    className={mergeClassNames(styles.button, className)}
  />
);
