"use client";

import { clsx } from "clsx";

import { jsonListRecipe } from "./JsonList.classes";

const styles = jsonListRecipe();

export const JsonList = ({
  depth,
  className,
  children,
}: {
  depth: number;
  className?: string;
  children?: React.ReactNode;
}) => <ul className={clsx(styles.list, depth > 0 && styles.nested, className)}>{children}</ul>;
