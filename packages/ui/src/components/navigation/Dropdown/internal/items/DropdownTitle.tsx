"use client";

import { Popover as PopoverPrimitive } from "@base-ui/react/popover";
import { useMergedRefs } from "@base-ui/utils/useMergedRefs";

import { mergeClassNames } from "../../../../../utilities/styling/mergeClassNames";

import { dropdownRecipe } from "../../Dropdown.classes";
import { type DropdownTitleProps } from "../../types/items/DropdownTitleProps";
import { useDropdownContext } from "../context/useDropdownContext";
import { useRegisterDropdownLabelElement } from "../context/useRegisterDropdownLabelElement";

const styles = dropdownRecipe();

export const DropdownTitle = ({ className, render, ref, ...props }: DropdownTitleProps) => {
  const { registerTitle } = useDropdownContext();
  const registerTitleElement = useRegisterDropdownLabelElement(registerTitle);
  const mergedRef = useMergedRefs(ref, registerTitleElement);

  return (
    <PopoverPrimitive.Title
      {...props}
      ref={mergedRef}
      render={render ?? <div />}
      className={mergeClassNames(styles.title, className)}
    />
  );
};
