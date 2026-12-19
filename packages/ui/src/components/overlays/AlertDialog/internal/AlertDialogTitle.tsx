"use client";

import { AlertDialog as AlertDialogPrimitive } from "@base-ui/react/alert-dialog";

import { mergeClassNames } from "../../../../utilities/styling/mergeClassNames";

import { dialogRecipe } from "../../internal/Dialog.classes";
import { type AlertDialogTitleProps } from "../types/sections/AlertDialogTitleProps";

const styles = dialogRecipe();

export const AlertDialogTitle = ({ className, ...props }: AlertDialogTitleProps) => (
  <AlertDialogPrimitive.Title {...props} className={mergeClassNames(styles.title, className)} />
);
