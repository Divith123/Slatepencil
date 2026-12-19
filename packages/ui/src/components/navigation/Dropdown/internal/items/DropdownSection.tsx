"use client";

import { isPositiveInteger } from "../../../../../utilities/guards/guards";
import { clsx } from "clsx";

import { MenuGroup } from "../../../../overlays/Menu/internal/items/MenuGroup";
import { MenuGroupLabel } from "../../../../overlays/Menu/internal/items/MenuGroupLabel";
import { isDefined } from "../../../../../utilities/guards/isDefined";

import { dropdownRecipe } from "../../Dropdown.classes";
import { type DropdownSectionProps } from "../../types/items/DropdownSectionProps";

const styles = dropdownRecipe();

export const DropdownSection = ({
  label,
  overflow,
  columns,
  style,
  className,
  children,
  ...props
}: DropdownSectionProps) => {
  const gridColumns = isPositiveInteger(columns) ? columns : undefined;

  return (
    <MenuGroup
      {...props}
      data-scrollable={overflow === "scroll" || undefined}
      data-dropdown-columns={gridColumns}
      style={{
        ...style,
        ...(isDefined(gridColumns) && {
          gridTemplateColumns: `repeat(${gridColumns}, minmax(0, 1fr))`,
        }),
      }}
      className={clsx(styles.section, className)}
    >
      {isDefined(label) && <MenuGroupLabel data-dropdown-section-label="">{label}</MenuGroupLabel>}
      {children}
    </MenuGroup>
  );
};
