"use client";

import { use } from "react";

import { NavigationDrawerContext } from "./NavigationDrawerContext";

/** State of the closest `NavigationDrawer`. Outside one, the drawer reads as expanded. */
export const useNavigationDrawer = () => use(NavigationDrawerContext);
