"use client";

import { Menu as MenuPrimitive } from "@base-ui/react/menu";
import { use } from "react";

import { useProvidedTextDirection } from "../../../../layout/DirectionProvider/internal/useProvidedTextDirection";
import { useThemeContainer } from "../../../../../theme";
import { mergeClassNames } from "../../../../../utilities/styling/mergeClassNames";

import { menuRecipe } from "../../Menu.classes";
import { type MenuPopupProps } from "../../types/root/MenuPopupProps";
import { MenuNestingContext } from "./MenuNestingContext";
import { MENU_POPUP_POSITION_DEFAULTS } from "./MenuPopupPositionDefaults";

const styles = menuRecipe();

export const MenuPopup = ({
  side,
  align,
  sideOffset,
  alignOffset,
  anchor,
  keepMounted,
  className,
  children,
  ...props
}: MenuPopupProps) => {
  const themeContainer = useThemeContainer();
  const direction = useProvidedTextDirection();
  const { container = themeContainer ?? undefined, ...popupProps } = props;
  const isNested = use(MenuNestingContext);
  const defaults = MENU_POPUP_POSITION_DEFAULTS[isNested ? "submenu" : "root"];

  return (
    <MenuPrimitive.Portal container={container} keepMounted={keepMounted}>
      <MenuPrimitive.Positioner
        dir={direction}
        side={side ?? defaults.side}
        align={align ?? defaults.align}
        sideOffset={sideOffset ?? defaults.sideOffset}
        alignOffset={alignOffset ?? defaults.alignOffset}
        anchor={anchor}
        className={styles.positioner}
      >
        <MenuPrimitive.Popup {...popupProps} className={mergeClassNames(styles.popup, className)}>
          {children}
        </MenuPrimitive.Popup>
      </MenuPrimitive.Positioner>
    </MenuPrimitive.Portal>
  );
};
