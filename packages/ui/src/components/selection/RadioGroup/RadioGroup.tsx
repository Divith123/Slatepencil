"use client";

import { RadioGroup as RadioGroupPrimitive } from "@base-ui/react/radio-group";

import { mergeClassNames } from "../../../utilities/styling/mergeClassNames";

import { radioGroupRecipe } from "./RadioGroup.classes";
import { type RadioGroupProps } from "./types/RadioGroupProps";

const styles = radioGroupRecipe();

export const RadioGroup = <TValue,>({ className, ...props }: RadioGroupProps<TValue>) => (
  <RadioGroupPrimitive {...props} className={mergeClassNames(styles.root, className)} />
);
