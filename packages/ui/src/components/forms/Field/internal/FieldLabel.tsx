"use client";

import { Field as FieldPrimitive } from "@base-ui/react/field";

import { mergeClassNames } from "../../../../utilities/styling/mergeClassNames";

import { fieldLabelRecipe } from "./FieldLabel.classes";

const styles = fieldLabelRecipe();

type FieldLabelProps = React.ComponentProps<typeof FieldPrimitive.Label>;

export function FieldLabel({ className, ...props }: FieldLabelProps) {
  return <FieldPrimitive.Label className={mergeClassNames(styles.label, className)} {...props} />;
}
