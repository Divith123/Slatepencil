"use client";

import { MenuItem } from "../MenuItem/MenuItem";
import { Avatar } from "../../data-display/Avatar/Avatar";
import { isDefined } from "../../../utilities/guards/isDefined";
import { type MenuItemAvatarProps } from "./types/MenuItemAvatarProps";

export const MenuItemAvatar = ({
  accent = "default",
  className,
  iconButtons,
  iconButtonsVisibility = "hover",
  onClick,
  onMouseEnter,
  onMouseLeave,
  testId,
  avatar,
  hasSubMenu = false,
  text,
  contextualText,
}: MenuItemAvatarProps) => {
  return (
    <MenuItem
      accent={accent}
      className={className}
      iconButtons={iconButtons}
      iconButtonsVisibility={iconButtonsVisibility}
      LeftComponent={
        isDefined(avatar) ? (
          <Avatar
            name={avatar.name}
            src={avatar.src}
            colorSeed={avatar.colorSeed}
            size={avatar.size}
            shape={avatar.shape}
          />
        ) : undefined
      }
      onClick={onClick}
      onMouseEnter={onMouseEnter}
      onMouseLeave={onMouseLeave}
      testId={testId}
      text={text}
      contextualText={contextualText}
      hasSubMenu={hasSubMenu}
    />
  );
};
