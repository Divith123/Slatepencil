"use client";

import { useRender } from "@base-ui/react/use-render";
import { clsx } from "clsx";

import { type TableRootProps } from "../types/TableRootProps";

import { tableRecipe } from "../Table.classes";

const styles = tableRecipe();

export const TableRoot = ({ className, render, ref, ...props }: TableRootProps) =>
  useRender({
    render,
    ref,
    props: { ...props, className: clsx(styles.root, className) },
  });
