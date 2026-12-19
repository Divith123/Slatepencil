"use client";

import { Autocomplete as AutocompletePrimitive } from "@base-ui/react/autocomplete";

import { mergeClassNames } from "../../../../utilities/styling/mergeClassNames";

import { autocompleteRecipe } from "../Autocomplete.classes";
import { type AutocompleteInputGroupProps } from "../types/AutocompleteInputGroupProps";

const styles = autocompleteRecipe();

export const AutocompleteInputGroup = ({ className, ...props }: AutocompleteInputGroupProps) => (
  <AutocompletePrimitive.InputGroup
    {...props}
    className={mergeClassNames(styles.inputGroup, className)}
  />
);
