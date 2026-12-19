"use client";

import { clsx } from "clsx";
import { type ComponentPropsWithRef } from "react";

import { Text } from "../../../../typography/Text/Text";

import { dropdownRecipe } from "../../Dropdown.classes";

const styles = dropdownRecipe();

export const DropdownEmpty = ({
  className,
  ...props
}: Omit<ComponentPropsWithRef<"div">, "color">) => (
  <Text {...props} role="status" aria-live="polite" className={clsx(styles.status, className)} />
);
