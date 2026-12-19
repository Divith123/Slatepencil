"use client";

import { useRender } from "@base-ui/react/use-render";
import { clsx } from "clsx";

import { dialogRecipe } from "../../internal/Dialog.classes";
import { type DialogHeaderProps } from "../types/sections/DialogHeaderProps";

const styles = dialogRecipe();

export const DialogHeader = ({ render, ref, className, ...props }: DialogHeaderProps) =>
  useRender({
    render,
    ref,
    props: { ...props, className: clsx(styles.header, className) },
  });
