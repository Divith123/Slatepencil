"use client";

import { Separator as SeparatorPrimitive } from "@base-ui/react/separator";

import { mergeClassNames } from "../../../utilities/styling/mergeClassNames";

import { separatorRecipe } from "./Separator.classes";
import { type SeparatorProps } from "./types/SeparatorProps";

const styles = separatorRecipe();

export const Separator = ({ className, ...props }: SeparatorProps) => (
  <SeparatorPrimitive {...props} className={mergeClassNames(styles.root, className)} />
);
