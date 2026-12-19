"use client";

import { useRender } from "@base-ui/react/use-render";
import { clsx } from "clsx";

import { dialogRecipe } from "../../internal/Dialog.classes";
import { type DialogBodyProps } from "../types/sections/DialogBodyProps";

const styles = dialogRecipe();

export const DialogBody = ({ render, ref, className, ...props }: DialogBodyProps) =>
  useRender({
    render,
    ref,
    props: { ...props, className: clsx(styles.body, className) },
  });
