"use client";

import { createContext } from "react";

export type NavigationDrawerContextValue = {
  expanded: boolean;
};

export const NavigationDrawerContext = createContext<NavigationDrawerContextValue>({
  expanded: true,
});
