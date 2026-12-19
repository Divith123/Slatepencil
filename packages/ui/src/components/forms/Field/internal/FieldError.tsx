"use client";

import { Field as FieldPrimitive } from "@base-ui/react/field";

import { mergeClassNames } from "../../../../utilities/styling/mergeClassNames";

import { fieldErrorRecipe } from "./FieldError.classes";

const styles = fieldErrorRecipe();

type FieldErrorProps = React.ComponentProps<typeof FieldPrimitive.Error>;

export function FieldError({ className, ...props }: FieldErrorProps) {
  return <FieldPrimitive.Error className={mergeClassNames(styles.error, className)} {...props} />;
}
