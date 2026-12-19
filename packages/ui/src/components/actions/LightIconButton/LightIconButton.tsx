"use client";

import { IconButton } from "../IconButton/IconButton";
import { mergeClassNames } from "../../../utilities/styling/mergeClassNames";

import { lightIconButtonRecipe } from "./LightIconButton.classes";
import { type LightIconButtonProps } from "./types/LightIconButtonProps";

const styles = lightIconButtonRecipe();

export const LightIconButton = ({
  className,
  emphasis = "standard",
  size = "sm",
  variant = "ghost",
  ...props
}: LightIconButtonProps) => (
  <IconButton
    {...props}
    size={size}
    variant={variant}
    data-emphasis={emphasis}
    className={mergeClassNames(styles.button, className)}
  />
);
