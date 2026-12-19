"use client";

import { MenuItemIconBoxContainer } from "./MenuItemIconBoxContainer";
import { TintedIconTile } from "../../../../data-display/TintedIconTile/TintedIconTile";
import { IconGripVertical, type IconComponent } from "../../../../../icons";
import { type ThemeColor, useTheme } from "../../../../../theme";
import { type MenuItemIconContainer } from "../../types/MenuItemIconContainer";

import { isDefined } from "../../../../../utilities/guards/isDefined";
import { clsx } from "clsx";

import { menuItemIconWithGripSwapRecipe } from "./MenuItemIconWithGripSwap.classes";

const styles = menuItemIconWithGripSwapRecipe();

export type MenuItemIconWithGripSwapProps = {
  LeftIcon: IconComponent | null | undefined;
  iconThemeColor?: ThemeColor | null;
  iconContainer?: MenuItemIconContainer;
  gripIconColor: string;
};

export const MenuItemIconWithGripSwap = ({
  LeftIcon,
  iconThemeColor,
  iconContainer = "none",
  gripIconColor,
}: MenuItemIconWithGripSwapProps) => {
  const theme = useTheme();

  if (!LeftIcon) {
    return null;
  }

  const iconContent = (
    <div className={styles.iconSwapContainer}>
      <div className={clsx(styles.defaultIcon, "grip-swap-default-icon")}>
        {isDefined(iconThemeColor) ? (
          <TintedIconTile
            icon={<LeftIcon size={theme.icon.size.md} />}
            color={iconThemeColor}
            style={{ width: theme.icon.size.md, height: theme.icon.size.md }}
          />
        ) : (
          <LeftIcon size={theme.icon.size.md} />
        )}
      </div>
      <div className={clsx(styles.hoverIcon, "grip-swap-hover-icon")}>
        <IconGripVertical size={theme.icon.size.md} color={gripIconColor} />
      </div>
    </div>
  );

  if (iconContainer !== "none" && !isDefined(iconThemeColor)) {
    return <MenuItemIconBoxContainer>{iconContent}</MenuItemIconBoxContainer>;
  }

  return iconContent;
};
