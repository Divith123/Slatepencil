"use client";

import { useRender } from "@base-ui/react/use-render";
import { clsx } from "clsx";

import { dropdownRecipe } from "../../Dropdown.classes";
import { type DropdownHeaderProps } from "../../types/items/DropdownHeaderProps";

const styles = dropdownRecipe();

export const DropdownHeader = ({ render, ref, className, ...props }: DropdownHeaderProps) =>
  useRender({
    render,
    ref,
    props: { ...props, className: clsx(styles.header, className) },
  });
