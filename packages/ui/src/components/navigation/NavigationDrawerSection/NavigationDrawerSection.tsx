"use client";

import { clsx } from "clsx";
import { useId } from "react";

import { IconChevronRight } from "../../../icons";
import { isDefined } from "../../../utilities/guards/isDefined";
import { isRenderableSlot } from "../../../utilities/guards/isRenderableSlot";
import { useNavigationDrawer } from "../NavigationDrawer/internal/useNavigationDrawer";

import { navigationDrawerSectionRecipe } from "./NavigationDrawerSection.classes";
import { type NavigationDrawerSectionProps } from "./types/NavigationDrawerSectionProps";

const styles = navigationDrawerSectionRecipe();

export const NavigationDrawerSection = ({
  title,
  open = true,
  onOpenChange,
  action,
  actionVisibility = "hover",
  className,
  children,
  ...props
}: NavigationDrawerSectionProps) => {
  const { expanded } = useNavigationDrawer();
  const titleId = useId();
  const hasTitle = isDefined(title) && expanded;
  const isCollapsible = isDefined(onOpenChange);
  const isOpen = !expanded || !isCollapsible || open;

  return (
    <div
      {...props}
      className={clsx(styles.root, className)}
      role={isDefined(title) ? "group" : undefined}
      aria-labelledby={isDefined(title) ? titleId : undefined}
    >
      {hasTitle && (
        <div className={styles.title} data-collapsible={isCollapsible || undefined}>
          {isCollapsible ? (
            <button
              type="button"
              className={styles.titleButton}
              aria-expanded={open}
              onClick={() => onOpenChange(!open)}
            >
              <span id={titleId} className={styles.label}>
                {title}
              </span>
              <IconChevronRight
                className={styles.chevron}
                data-open={open || undefined}
                aria-hidden
              />
            </button>
          ) : (
            <span id={titleId} className={styles.label}>
              {title}
            </span>
          )}
          {isRenderableSlot(action) && (
            <span className={styles.action} data-visibility={actionVisibility}>
              {action}
            </span>
          )}
        </div>
      )}
      {!hasTitle && isDefined(title) && (
        <span id={titleId} hidden>
          {title}
        </span>
      )}
      <div className={styles.collapse} data-open={isOpen || undefined} inert={!isOpen || undefined}>
        <div className={styles.items}>{children}</div>
      </div>
    </div>
  );
};
