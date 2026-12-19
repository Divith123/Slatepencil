"use client";

import { useJsonTreeContextOrThrow } from "../hooks/useJsonTreeContextOrThrow";
import { IconChevronDown } from "../../../../../icons";
import { VisuallyHidden } from "../../../../accessibility/VisuallyHidden/VisuallyHidden";
import { themeCssVariables, useTheme } from "../../../../../theme";
import { clsx } from "clsx";

import { jsonArrowRecipe } from "./JsonArrow.classes";

const styles = jsonArrowRecipe();

export const JsonArrow = ({
  isOpen,
  onClick,
  variant,
}: {
  isOpen: boolean;
  onClick: () => void;
  variant?: "pink" | "red";
}) => {
  const theme = useTheme();
  const { arrowButtonCollapsedLabel, arrowButtonExpandedLabel } = useJsonTreeContextOrThrow();

  const iconColor =
    variant === "pink"
      ? themeCssVariables.color.pink
      : variant === "red"
        ? themeCssVariables.font.color.danger
        : themeCssVariables.font.color.secondary;

  return (
    <button className={clsx(styles.button, variant === "red" && styles.red)} onClick={onClick}>
      <VisuallyHidden>
        {isOpen ? arrowButtonExpandedLabel : arrowButtonCollapsedLabel}
      </VisuallyHidden>

      <div className={styles.chevron} data-open={isOpen || undefined}>
        <IconChevronDown size={theme.icon.size.md} color={iconColor} />
      </div>
    </button>
  );
};
