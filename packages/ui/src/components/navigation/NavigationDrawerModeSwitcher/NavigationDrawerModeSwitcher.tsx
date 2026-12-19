"use client";

import { clsx } from "clsx";

import { Tooltip } from "../../overlays/Tooltip/Tooltip";
import { useNavigationDrawer } from "../NavigationDrawer/internal/useNavigationDrawer";

import { navigationDrawerModeSwitcherRecipe } from "./NavigationDrawerModeSwitcher.classes";
import { type NavigationDrawerModeSwitcherProps } from "./types/NavigationDrawerModeSwitcherProps";

const styles = navigationDrawerModeSwitcherRecipe();

export const NavigationDrawerModeSwitcher = ({
  modes,
  value,
  onValueChange,
  className,
  "aria-label": ariaLabel = "Navigation modes",
  ...props
}: NavigationDrawerModeSwitcherProps) => {
  const { expanded } = useNavigationDrawer();

  return (
    <div className={styles.root}>
      <div
        {...props}
        role="group"
        aria-label={ariaLabel}
        className={clsx(styles.modes, className)}
        data-collapsed={!expanded || undefined}
      >
        {modes.map((mode) => {
          const Icon = mode.icon;
          const isActive = mode.value === value;

          return (
            <Tooltip
              key={mode.value}
              content={mode.disabled ? (mode.disabledReason ?? mode.label) : mode.label}
              side={expanded ? "bottom" : "right"}
              delay={0}
              disabled={expanded && !mode.disabled}
            >
              <button
                type="button"
                className={styles.mode}
                aria-label={mode.label}
                aria-current={isActive ? "true" : undefined}
                aria-disabled={mode.disabled || undefined}
                data-active={isActive || undefined}
                data-disabled={mode.disabled || undefined}
                onClick={() => {
                  if (!mode.disabled) onValueChange(mode.value);
                }}
              >
                <span className={styles.icon}>
                  <Icon aria-hidden />
                </span>
                <span className={styles.labelClip}>
                  <span className={styles.label}>{mode.label}</span>
                </span>
              </button>
            </Tooltip>
          );
        })}
      </div>
    </div>
  );
};
