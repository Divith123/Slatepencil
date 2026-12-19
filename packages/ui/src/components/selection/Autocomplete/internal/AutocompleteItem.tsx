"use client";

import { Autocomplete as AutocompletePrimitive } from "@base-ui/react/autocomplete";

import { listItemRecipe } from "../../../navigation/ListItem/ListItem.classes";
import { mergeClassNames } from "../../../../utilities/styling/mergeClassNames";
import { OptionItemParts } from "../../internal/OptionItemParts";

import { type AutocompleteItemProps } from "../types/AutocompleteItemProps";

const listItemStyles = listItemRecipe();

export const AutocompleteItem = ({
  className,
  children,
  startIcon,
  endIcon,
  description,
  descriptionPlacement,
  ...props
}: AutocompleteItemProps) => (
  <AutocompletePrimitive.Item
    {...props}
    className={mergeClassNames(listItemStyles.root, className)}
    data-color="neutral"
  >
    <OptionItemParts
      startIcon={startIcon}
      endIcon={endIcon}
      description={description}
      descriptionPlacement={descriptionPlacement}
    >
      <div className={listItemStyles.text}>{children}</div>
    </OptionItemParts>
  </AutocompletePrimitive.Item>
);
