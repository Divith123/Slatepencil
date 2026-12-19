"use client";

import { Tabs as TabsPrimitive } from "@base-ui/react/tabs";

import { mergeClassNames } from "../../../../utilities/styling/mergeClassNames";

import { tabRecipe } from "../../internal/tab/Tab.classes";
import { TabsTabContent } from "../../internal/tab/TabsTabContent";
import { type TabsTabProps } from "../types/TabsTabProps";

const styles = tabRecipe();

export const TabsTab = ({
  className,
  children,
  startIcon,
  endIcon,
  badge,
  highlighted = false,
  size = "sm",
  ...props
}: TabsTabProps) => (
  <TabsPrimitive.Tab
    data-foley-change="tick"
    {...props}
    className={mergeClassNames(styles.tab, className)}
    data-size={size}
    data-highlighted={highlighted || undefined}
  >
    <TabsTabContent startIcon={startIcon} endIcon={endIcon} badge={badge}>
      {children}
    </TabsTabContent>
  </TabsPrimitive.Tab>
);
