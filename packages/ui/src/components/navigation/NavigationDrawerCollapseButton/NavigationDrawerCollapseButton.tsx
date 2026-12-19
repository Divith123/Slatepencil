"use client";

import { IconLayoutSidebarLeftCollapse, IconLayoutSidebarLeftExpand } from "../../../icons";
import { LightIconButton } from "../../actions/LightIconButton/LightIconButton";

import { type NavigationDrawerCollapseButtonProps } from "./types/NavigationDrawerCollapseButtonProps";

export const NavigationDrawerCollapseButton = ({
  action = "collapse",
  label = action === "collapse" ? "Collapse navigation" : "Expand navigation",
  ...props
}: NavigationDrawerCollapseButtonProps) => {
  const Icon = action === "collapse" ? IconLayoutSidebarLeftCollapse : IconLayoutSidebarLeftExpand;

  return (
    <LightIconButton size="sm" {...props} aria-label={label} tooltip={label}>
      <Icon />
    </LightIconButton>
  );
};
