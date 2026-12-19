"use client";

import { isNonEmptyString } from "../../../utilities/guards/guards";
import { isDefined } from "../../../utilities/guards/isDefined";
import { clsx } from "clsx";

import { Tooltip } from "../../overlays/Tooltip/Tooltip";
import { useTheme } from "../../../theme";

import { menuPickerRecipe } from "./MenuPicker.classes";

import { type MenuPickerProps } from "./types/MenuPickerProps";

const styles = menuPickerRecipe();

export const MenuPicker = ({
  id,
  icon: Icon,
  label,
  selected = false,
  disabled = false,
  labelDisplay = "shown",
  onClick,
  className,
  testId,
  tooltipContent,
  tooltipDelay = 0,
  tooltipOffset = 5,
}: MenuPickerProps) => {
  const theme = useTheme();

  return (
    <Tooltip
      content={tooltipContent}
      disabled={!isNonEmptyString(tooltipContent)}
      sideOffset={tooltipOffset}
      side="bottom"
      positionMethod="fixed"
      delay={tooltipDelay}
    >
      <button
        type="button"
        id={id}
        disabled={disabled}
        onClick={onClick}
        className={clsx(styles.menuPicker, className)}
        data-testid={testId}
        data-selected={selected ? "" : undefined}
        aria-pressed={selected}
        aria-disabled={disabled}
        aria-label={label}
      >
        <span className={styles.iconContainer}>
          <Icon size={theme.icon.size.md} />
        </span>

        {isDefined(label) && labelDisplay === "shown" && (
          <span
            className={styles.label}
            data-selected={selected ? "" : undefined}
            data-disabled={disabled ? "" : undefined}
          >
            {label}
          </span>
        )}
      </button>
    </Tooltip>
  );
};
