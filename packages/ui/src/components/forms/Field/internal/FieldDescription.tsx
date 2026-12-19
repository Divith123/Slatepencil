"use client";

import { Field as FieldPrimitive } from "@base-ui/react/field";

import { mergeClassNames } from "../../../../utilities/styling/mergeClassNames";

import { fieldDescriptionRecipe } from "./FieldDescription.classes";

const styles = fieldDescriptionRecipe();

type FieldDescriptionProps = React.ComponentProps<typeof FieldPrimitive.Description>;

export function FieldDescription({ className, ...props }: FieldDescriptionProps) {
  return (
    <FieldPrimitive.Description
      className={mergeClassNames(styles.description, className)}
      {...props}
    />
  );
}
