"use client";

import { Tabs as TabsPrimitive } from "@base-ui/react/tabs";

import { mergeClassNames } from "../../../../utilities/styling/mergeClassNames";

import { tabRecipe } from "../../internal/tab/Tab.classes";
import { type TabsRootProps } from "../types/TabsRootProps";

const styles = tabRecipe();

export const TabsRoot = ({ className, ...props }: TabsRootProps) => (
  <TabsPrimitive.Root {...props} className={mergeClassNames(styles.root, className)} />
);
