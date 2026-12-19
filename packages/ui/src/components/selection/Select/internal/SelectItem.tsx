"use client";

import { Select as SelectPrimitive } from "@base-ui/react/select";
import { clsx } from "clsx";

import { IconCheck } from "../../../../icons";
import { listItemRecipe } from "../../../navigation/ListItem/ListItem.classes";
import { mergeClassNames } from "../../../../utilities/styling/mergeClassNames";
import { OptionItemParts } from "../../internal/OptionItemParts";

import { selectRecipe } from "../Select.classes";
import { type SelectItemProps } from "../types/SelectItemProps";

const styles = selectRecipe();

const listItemStyles = listItemRecipe();

export const SelectItem = ({
  className,
  children,
  startIcon,
  endIcon,
  description,
  descriptionPlacement,
  ...props
}: SelectItemProps) => (
  <SelectPrimitive.Item
    {...props}
    className={mergeClassNames(clsx(listItemStyles.root, styles.item), className)}
    data-color="neutral"
    data-indicator="check"
  >
    <OptionItemParts
      startIcon={startIcon}
      endIcon={endIcon}
      description={description}
      descriptionPlacement={descriptionPlacement}
    >
      <SelectPrimitive.ItemText className={listItemStyles.text}>
        {children}
      </SelectPrimitive.ItemText>
    </OptionItemParts>
    <SelectPrimitive.ItemIndicator className={styles.indicator}>
      <IconCheck className={listItemStyles.checkIndicator} />
    </SelectPrimitive.ItemIndicator>
  </SelectPrimitive.Item>
);
