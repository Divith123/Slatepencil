"use client";

import { useDirection } from "@base-ui/react/direction-provider";
import { Tabs as TabsPrimitive } from "@base-ui/react/tabs";

import { mergeClassNames } from "../../../../utilities/styling/mergeClassNames";

import { tabRecipe } from "../../internal/tab/Tab.classes";
import { type TabsListProps } from "../types/TabsListProps";
import { focusNextEnabledTab } from "./focusNextEnabledTab";

const styles = tabRecipe();

export const TabsList = ({
  className,
  children,
  onKeyDown,
  loopFocus = true,
  ...props
}: TabsListProps) => {
  const direction = useDirection();

  const handleKeyDown: TabsListProps["onKeyDown"] = (event) => {
    onKeyDown?.(event);

    if (event.defaultPrevented) {
      event.preventBaseUIHandler();
      return;
    }

    if (event.baseUIHandlerPrevented) {
      return;
    }

    focusNextEnabledTab({ event, direction, loopFocus });
  };

  return (
    <TabsPrimitive.List
      {...props}
      loopFocus={loopFocus}
      onKeyDown={handleKeyDown}
      className={mergeClassNames(styles.list, className)}
    >
      {children}
      <TabsPrimitive.Indicator className={styles.indicator} />
    </TabsPrimitive.List>
  );
};
