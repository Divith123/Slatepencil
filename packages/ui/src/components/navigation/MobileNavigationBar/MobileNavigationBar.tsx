"use client";

import { clsx } from "clsx";

import { IconButton } from "../../actions/IconButton/IconButton";

import { useBarVisibleOnScroll } from "./internal/useBarVisibleOnScroll";
import { mobileNavigationBarRecipe } from "./MobileNavigationBar.classes";
import { type MobileNavigationBarProps } from "./types/MobileNavigationBarProps";

const styles = mobileNavigationBarRecipe();

export const MobileNavigationBar = ({
  items,
  activeItem,
  hidden = false,
  resetKey,
  className,
  ...props
}: MobileNavigationBarProps) => {
  const isVisibleOnScroll = useBarVisibleOnScroll(resetKey);
  const isHidden = hidden || !isVisibleOnScroll;

  return (
    <div className={styles.floating}>
      <nav
        {...props}
        className={clsx(styles.bar, className)}
        data-hidden={isHidden || undefined}
        aria-hidden={isHidden}
        inert={isHidden || undefined}
      >
        {items.map(({ name, label, icon: Icon, onClick }) => (
          <IconButton
            key={name}
            className={styles.item}
            variant="ghost"
            shape="round"
            aria-label={label}
            aria-pressed={activeItem === name}
            onClick={onClick}
            tabIndex={isHidden ? -1 : 0}
          >
            <Icon aria-hidden />
          </IconButton>
        ))}
      </nav>
    </div>
  );
};
