"use client";

import { AlertDialog as AlertDialogPrimitive } from "@base-ui/react/alert-dialog";

import { mergeClassNames } from "../../../../utilities/styling/mergeClassNames";

import { dialogRecipe } from "../../internal/Dialog.classes";
import { type AlertDialogDescriptionProps } from "../types/sections/AlertDialogDescriptionProps";

const styles = dialogRecipe();

export const AlertDialogDescription = ({ className, ...props }: AlertDialogDescriptionProps) => (
  <AlertDialogPrimitive.Description
    {...props}
    className={mergeClassNames(styles.description, className)}
  />
);
