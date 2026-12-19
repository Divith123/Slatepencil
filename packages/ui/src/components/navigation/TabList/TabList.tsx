"use client";

import { clsx } from "clsx";

import { TabButton } from "../TabButton/TabButton";

import { tabListRecipe } from "./TabList.classes";
import { type TabListProps } from "./types/TabListProps";

const styles = tabListRecipe();

export const TabList = ({
  tabs,
  value,
  onValueChange,
  align = "start",
  className,
  ...props
}: TabListProps) => (
  <nav
    data-tour="tabs"
    {...props}
    data-centered={align === "center" || undefined}
    className={clsx(styles.root, className)}
  >
    <div className={styles.inner}>
      <div className={styles.row}>
        {tabs.map((tab) => {
          const Icon = tab.icon;
          return (
            <TabButton
              key={tab.id}
              render={tab.render}
              active={tab.id === value}
              aria-current={tab.id === value ? "page" : undefined}
              disabled={tab.disabled}
              startIcon={Icon ? <Icon /> : undefined}
              badge={tab.badge}
              onClick={onValueChange ? () => onValueChange(tab.id) : undefined}
            >
              {tab.label}
            </TabButton>
          );
        })}
      </div>
    </div>
  </nav>
);
