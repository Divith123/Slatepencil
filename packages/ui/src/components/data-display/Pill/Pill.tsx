"use client";

import { type IconComponent } from "../../../icons";
import { clsx } from "clsx";

import { pillRecipe } from "./Pill.classes";

const styles = pillRecipe();

type PillProps = {
  className?: string;
  label?: string;
  Icon?: IconComponent;
  size?: "sm" | "md";
  color?: "tertiary" | "inherit";
};

export const Pill = ({ className, label, Icon, size = "sm", color = "tertiary" }: PillProps) => {
  return (
    <span className={clsx(styles.pill, className)} data-size={size} data-color={color}>
      {Icon && <Icon size={12} />}
      {label}
    </span>
  );
};
