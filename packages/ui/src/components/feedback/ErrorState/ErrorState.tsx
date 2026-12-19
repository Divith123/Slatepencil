"use client";

import { clsx } from "clsx";
import { type ComponentPropsWithRef } from "react";

import { errorStateRecipe } from "./ErrorState.classes";

const styles = errorStateRecipe();

const ErrorStateRoot = ({ className, ...props }: ComponentPropsWithRef<"div">) => (
  <div {...props} className={clsx(styles.root, className)} />
);

const ErrorStateContent = ({ className, ...props }: ComponentPropsWithRef<"div">) => (
  <div {...props} className={clsx(styles.content, className)} />
);

const ErrorStateTitle = ({ className, ...props }: ComponentPropsWithRef<"div">) => (
  <div {...props} className={clsx(styles.title, className)} />
);

const ErrorStateDescription = ({ className, ...props }: ComponentPropsWithRef<"div">) => (
  <div {...props} className={clsx(styles.description, className)} />
);

/** A centred message for a view that failed to load. Compose `Root`, `Content`, `Title` and `Description`. */
export const ErrorState = {
  Root: ErrorStateRoot,
  Content: ErrorStateContent,
  Title: ErrorStateTitle,
  Description: ErrorStateDescription,
};
