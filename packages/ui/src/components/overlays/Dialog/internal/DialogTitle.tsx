"use client";

import { Dialog as DialogPrimitive } from "@base-ui/react/dialog";

import { Heading } from "../../../typography/Heading/Heading";
import { mergeClassNames } from "../../../../utilities/styling/mergeClassNames";

import { type DialogTitleProps } from "../types/sections/DialogTitleProps";

import { dialogTitleRecipe } from "./DialogTitle.classes";

const styles = dialogTitleRecipe();

export const DialogTitle = ({
  level = 2,
  size = "lg",
  color = "primary",
  className,
  render,
  ...props
}: DialogTitleProps) => (
  <DialogPrimitive.Title
    {...props}
    className={mergeClassNames(styles.title, className)}
    render={<Heading level={level} size={size} color={color} render={render} />}
  />
);
