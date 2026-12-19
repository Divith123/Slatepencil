"use client";

import { Autocomplete as AutocompletePrimitive } from "@base-ui/react/autocomplete";
import { clsx } from "clsx";
import { use } from "react";

import { inputRecipe } from "../../../inputs/Input/Input.classes";
import { InputGroupContext } from "../../../inputs/InputGroup/internal/InputGroupContext";
import { mergeClassNames } from "../../../../utilities/styling/mergeClassNames";
import { isDefined } from "../../../../utilities/guards/isDefined";

import { type AutocompleteInputProps } from "../types/AutocompleteInputProps";

const inputStyles = inputRecipe();

export const AutocompleteInput = ({
  size,
  className,
  onKeyDown,
  ...props
}: AutocompleteInputProps) => {
  const inputGroup = use(InputGroupContext);
  const resolvedSize = size ?? inputGroup?.size ?? "md";

  return (
    <AutocompletePrimitive.Input
      {...props}
      className={mergeClassNames(clsx(inputStyles.input, inputStyles[resolvedSize]), className)}
      data-grouped={isDefined(inputGroup) || undefined}
      onKeyDown={(event) => {
        onKeyDown?.(event);

        if (event.defaultPrevented) {
          event.preventBaseUIHandler();
        }
      }}
    />
  );
};
