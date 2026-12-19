"use client";

import { Autocomplete as AutocompletePrimitive } from "@base-ui/react/autocomplete";

import { mergeClassNames } from "../../../../utilities/styling/mergeClassNames";

import { autocompleteRecipe } from "../Autocomplete.classes";
import { type AutocompleteListProps } from "../types/AutocompleteListProps";

const styles = autocompleteRecipe();

export const AutocompleteList = ({ className, ...props }: AutocompleteListProps) => (
  <AutocompletePrimitive.List {...props} className={mergeClassNames(styles.list, className)} />
);
