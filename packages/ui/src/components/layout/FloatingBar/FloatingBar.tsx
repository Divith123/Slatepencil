"use client";

import { clsx } from "clsx";

import { floatingBarRecipe } from "./FloatingBar.classes";
import { type FloatingBarProps } from "./types/FloatingBarProps";

const styles = floatingBarRecipe();

export const FloatingBar = ({ open, className, children, ref, ...props }: FloatingBarProps) => (
  <div
    role="toolbar"
    {...props}
    ref={ref}
    inert={!open}
    data-open={open || undefined}
    className={clsx(styles.root, className)}
  >
    {children}
  </div>
);
