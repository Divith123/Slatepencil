"use client";

import { Button } from "../Button/Button";
import { type ButtonProps } from "../Button/types/ButtonProps";
import { mergeClassNames } from "../../../utilities/styling/mergeClassNames";

import { mainButtonRecipe } from "./MainButton.classes";

const styles = mainButtonRecipe();

export const MainButton = ({
  className,
  elevation = "raised",
  variant = "solid",
  ...props
}: ButtonProps) => (
  <Button
    {...props}
    elevation={elevation}
    variant={variant}
    className={mergeClassNames(styles.button, className)}
  />
);
