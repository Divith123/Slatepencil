"use client";

import { Menu as MenuPrimitive } from "@base-ui/react/menu";

import { type MenuSubmenuTriggerProps } from "../../types/root/MenuSubmenuTriggerProps";

import { getMenuListItemProps } from "../items/getMenuListItemProps";

export const MenuSubmenuTrigger = (props: MenuSubmenuTriggerProps) => (
  <MenuPrimitive.SubmenuTrigger
    {...getMenuListItemProps<MenuPrimitive.SubmenuTrigger.State, MenuSubmenuTriggerProps>({
      props,
      getListItemState: () => ({ hasSubmenu: true }),
    })}
  />
);
