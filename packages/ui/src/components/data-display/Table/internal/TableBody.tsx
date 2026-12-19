"use client";

import { useRender } from "@base-ui/react/use-render";
import { clsx } from "clsx";

import { type TableBodyProps } from "../types/TableBodyProps";

import { tableRecipe } from "../Table.classes";

const styles = tableRecipe();

export const TableBody = ({ className, render, ref, ...props }: TableBodyProps) =>
  useRender({
    render,
    ref,
    props: { ...props, className: clsx(styles.body, className) },
  });
