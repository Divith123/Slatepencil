"use client";

import { clsx } from "clsx";
import { type ComponentPropsWithRef, type CSSProperties } from "react";

import { emptyStateRecipe } from "./EmptyState.classes";

const styles = emptyStateRecipe();

type EmptyStateRootProps = ComponentPropsWithRef<"div"> & {
  /** Width of the block; fills its container when omitted. A number is pixels. */
  width?: number | string;
};

const EmptyStateRoot = ({ width, className, style, ...props }: EmptyStateRootProps) => (
  <div
    {...props}
    className={clsx(styles.root, className)}
    style={
      width === undefined
        ? style
        : ({
            ...style,
            "--empty-state-width": typeof width === "number" ? `${width}px` : width,
          } as CSSProperties)
    }
  />
);

const EmptyStateContent = ({ className, ...props }: ComponentPropsWithRef<"div">) => (
  <div {...props} className={clsx(styles.content, className)} />
);

const EmptyStateTitle = ({ className, ...props }: ComponentPropsWithRef<"div">) => (
  <div {...props} className={clsx(styles.title, className)} />
);

const EmptyStateDescription = ({ className, ...props }: ComponentPropsWithRef<"div">) => (
  <div {...props} className={clsx(styles.description, className)} />
);

/** A centred message for a view with nothing to show yet. Compose `Root`, `Content`, `Title` and `Description`. */
export const EmptyState = {
  Root: EmptyStateRoot,
  Content: EmptyStateContent,
  Title: EmptyStateTitle,
  Description: EmptyStateDescription,
};
