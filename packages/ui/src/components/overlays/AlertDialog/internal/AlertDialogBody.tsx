"use client";

import { useRender } from "@base-ui/react/use-render";
import { clsx } from "clsx";

import { dialogRecipe } from "../../internal/Dialog.classes";
import { type AlertDialogBodyProps } from "../types/sections/AlertDialogBodyProps";

const styles = dialogRecipe();

export const AlertDialogBody = ({ render, ref, className, ...props }: AlertDialogBodyProps) =>
  useRender({
    render,
    ref,
    props: { ...props, className: clsx(styles.body, className) },
  });
