"use client";

import { Input } from "../../../../inputs/Input/Input";
import { mergeClassNames } from "../../../../../utilities/styling/mergeClassNames";

import { dropdownRecipe } from "../../Dropdown.classes";
import { type DropdownSearchProps } from "../../types/structure/DropdownSearchProps";
import { useDropdownContext } from "../context/useDropdownContext";

const styles = dropdownRecipe();

export const DropdownSearch = ({ onValueChange, className, ...props }: DropdownSearchProps) => {
  const { searchTargetId } = useDropdownContext();

  return (
    <div className={styles.searchContainer}>
      <Input
        type="search"
        autoComplete="off"
        aria-activedescendant={searchTargetId}
        {...props}
        data-dropdown-search=""
        className={mergeClassNames(styles.search, className)}
        onValueChange={(value) => onValueChange?.(value)}
      />
    </div>
  );
};
