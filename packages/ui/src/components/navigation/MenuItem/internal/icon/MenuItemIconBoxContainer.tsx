"use client";

import { clsx } from "clsx";
import { type ReactNode } from "react";

import { menuItemIconBoxContainerRecipe } from "./MenuItemIconBoxContainer.classes";

const styles = menuItemIconBoxContainerRecipe();

const StyledIconContainer = ({
  children,
  className,
  background = "filled",
}: {
  children?: ReactNode;
  className?: string;
  background?: "plain" | "filled";
}) => (
  <div
    className={clsx(
      styles.iconContainer,
      background === "filled" && styles.withBackground,
      className,
    )}
  >
    {children}
  </div>
);

export { StyledIconContainer as MenuItemIconBoxContainer };
