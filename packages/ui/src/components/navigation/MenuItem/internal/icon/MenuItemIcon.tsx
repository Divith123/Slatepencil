"use client";

import { MenuItemIconBoxContainer } from "./MenuItemIconBoxContainer";
import { TintedIconTile } from "../../../../data-display/TintedIconTile/TintedIconTile";
import { type IconComponent } from "../../../../../icons";
import { type ThemeColor, useTheme } from "../../../../../theme";
import { type MenuItemIconContainer } from "../../types/MenuItemIconContainer";

import { isDefined } from "../../../../../utilities/guards/isDefined";

export type MenuItemIconProps = {
  Icon: IconComponent | null | undefined;
  iconThemeColor?: ThemeColor | null;
  container?: MenuItemIconContainer;
};

export const MenuItemIcon = ({ Icon, iconThemeColor, container = "none" }: MenuItemIconProps) => {
  const theme = useTheme();

  if (!Icon) {
    return null;
  }

  if (isDefined(iconThemeColor)) {
    return (
      <TintedIconTile
        icon={<Icon size={theme.icon.size.md} />}
        color={iconThemeColor}
        style={{ width: theme.icon.size.md, height: theme.icon.size.md }}
      />
    );
  }

  const iconElement = <Icon size={theme.icon.size.md} />;

  if (container !== "none") {
    return (
      <MenuItemIconBoxContainer background={container}>{iconElement}</MenuItemIconBoxContainer>
    );
  }

  return iconElement;
};
