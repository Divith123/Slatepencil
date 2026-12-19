"use client";

import { Dialog as DialogPrimitive } from "@base-ui/react/dialog";

import { mergeClassNames } from "../../../../utilities/styling/mergeClassNames";

import { dialogRecipe } from "../../internal/Dialog.classes";
import { type DialogDescriptionProps } from "../types/sections/DialogDescriptionProps";

const styles = dialogRecipe();

export const DialogDescription = ({ className, ...props }: DialogDescriptionProps) => (
  <DialogPrimitive.Description
    {...props}
    className={mergeClassNames(styles.description, className)}
  />
);
