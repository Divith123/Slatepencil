"use client";

import { Tabs as TabsPrimitive } from "@base-ui/react/tabs";

import { mergeClassNames } from "../../../../utilities/styling/mergeClassNames";

import { tabRecipe } from "../../internal/tab/Tab.classes";
import { type TabsPanelProps } from "../types/TabsPanelProps";

const styles = tabRecipe();

export const TabsPanel = ({ className, ...props }: TabsPanelProps) => (
  <TabsPrimitive.Panel {...props} className={mergeClassNames(styles.panel, className)} />
);
