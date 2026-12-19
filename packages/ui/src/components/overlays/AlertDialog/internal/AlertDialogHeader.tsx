"use client";

import { useRender } from "@base-ui/react/use-render";
import { clsx } from "clsx";

import { dialogRecipe } from "../../internal/Dialog.classes";
import { type AlertDialogHeaderProps } from "../types/sections/AlertDialogHeaderProps";

const styles = dialogRecipe();

export const AlertDialogHeader = ({ render, ref, className, ...props }: AlertDialogHeaderProps) =>
  useRender({
    render,
    ref,
    props: { ...props, className: clsx(styles.header, className) },
  });
