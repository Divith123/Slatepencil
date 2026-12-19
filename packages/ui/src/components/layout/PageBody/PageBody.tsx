"use client";

import { clsx } from "clsx";

import { pageBodyRecipe } from "./PageBody.classes";
import { type PageBodyProps } from "./types/PageBodyProps";

const styles = pageBodyRecipe();

export const PageBody = ({ className, ...props }: PageBodyProps) => (
  <main {...props} className={clsx(styles.root, className)} />
);
