"use client";

import { isNonEmptyString } from "../../../utilities/guards/guards";
import { useId } from "react";
import { type SearchInputProps } from "./types/SearchInputProps";

import { IconFilter, IconSearch } from "../../../icons";
import { Button } from "../../actions/Button/Button";
import { Input } from "../Input/Input";
import { InputGroup } from "../InputGroup/InputGroup";
import { useTheme } from "../../../theme";

import { searchInputRecipe } from "./SearchInput.classes";

const styles = searchInputRecipe();

export const SearchInput = ({
  placeholder,
  filterDropdown,
  size = "md",
  id,
  filterButtonAriaLabel = "Filter",
  "aria-label": ariaLabel,
  "aria-labelledby": ariaLabelledby,
  ...props
}: SearchInputProps) => {
  const theme = useTheme();
  const generatedId = useId();
  const inputId = id ?? generatedId;

  const filterButton = (
    <Button
      variant="outline"
      size={size}
      aria-label={filterButtonAriaLabel}
      startIcon={<IconFilter size={theme.icon.size.md} />}
      className={styles.filterButton}
    />
  );

  return (
    <div className={styles.wrapper}>
      <InputGroup
        className={styles.inputGroup}
        size={size}
        startElement={
          <IconSearch className={styles.searchIcon} size={theme.icon.size.md} aria-hidden />
        }
      >
        <Input
          {...props}
          id={inputId}
          placeholder={placeholder}
          aria-label={isNonEmptyString(ariaLabelledby) ? undefined : (ariaLabel ?? placeholder)}
          aria-labelledby={ariaLabelledby}
        />
      </InputGroup>
      {filterDropdown?.(filterButton)}
    </div>
  );
};
