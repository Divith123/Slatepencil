"use client";

import { useRender } from "@base-ui/react/use-render";
import { clsx } from "clsx";

import { dialogRecipe } from "../../internal/Dialog.classes";
import { type AlertDialogFooterProps } from "../types/sections/AlertDialogFooterProps";

const styles = dialogRecipe();

export const AlertDialogFooter = ({ render, ref, className, ...props }: AlertDialogFooterProps) =>
  useRender({
    render,
    ref,
    props: { ...props, className: clsx(styles.footer, className) },
  });
