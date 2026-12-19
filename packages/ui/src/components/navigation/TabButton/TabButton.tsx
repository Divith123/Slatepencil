"use client";

import { clsx } from "clsx";

import { Button } from "../../actions/Button/Button";
import { TabsTabContent } from "../internal/tab/TabsTabContent";
import { mergeClassNames } from "../../../utilities/styling/mergeClassNames";

import { tabRecipe } from "../internal/tab/Tab.classes";
import { tabButtonRecipe } from "./TabButton.classes";
import { type TabButtonProps } from "./types/TabButtonProps";

const tabStyles = tabRecipe();

const styles = tabButtonRecipe();

export const TabButton = ({
  active = false,
  className,
  children,
  startIcon,
  endIcon,
  badge,
  size = "sm",
  ...props
}: TabButtonProps) => (
  <Button
    data-foley-click={active || props.disabled ? undefined : "tick"}
    {...props}
    variant="ghost"
    size={size}
    data-active={active || undefined}
    className={mergeClassNames(clsx(tabStyles.tab, styles.button), className)}
  >
    <TabsTabContent startIcon={startIcon} endIcon={endIcon} badge={badge}>
      {children}
    </TabsTabContent>
  </Button>
);
