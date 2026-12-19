"use client";

import { useRender } from "@base-ui/react/use-render";
import { clsx } from "clsx";

import { dialogRecipe } from "../../internal/Dialog.classes";
import { type DialogFooterProps } from "../types/sections/DialogFooterProps";

const styles = dialogRecipe();

export const DialogFooter = ({ render, ref, className, ...props }: DialogFooterProps) =>
  useRender({
    render,
    ref,
    props: { ...props, className: clsx(styles.footer, className) },
  });
