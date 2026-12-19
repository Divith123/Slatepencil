"use client";

import { Autocomplete as AutocompletePrimitive } from "@base-ui/react/autocomplete";

import { mergeClassNames } from "../../../../utilities/styling/mergeClassNames";

import { autocompleteRecipe } from "../Autocomplete.classes";
import { type AutocompleteEmptyProps } from "../types/AutocompleteEmptyProps";

const styles = autocompleteRecipe();

export const AutocompleteEmpty = ({ className, ...props }: AutocompleteEmptyProps) => (
  <AutocompletePrimitive.Empty {...props} className={mergeClassNames(styles.empty, className)} />
);
