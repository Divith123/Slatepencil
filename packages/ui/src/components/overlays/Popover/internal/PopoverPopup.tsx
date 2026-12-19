"use client";

import { Popover as PopoverPrimitive } from "@base-ui/react/popover";

import { useProvidedTextDirection } from "../../../layout/DirectionProvider/internal/useProvidedTextDirection";
import { useThemeContainer } from "../../../../theme";
import { mergeClassNames } from "../../../../utilities/styling/mergeClassNames";

import { popoverRecipe } from "../Popover.classes";
import { type PopoverPopupProps } from "../types/PopoverPopupProps";

const styles = popoverRecipe();

export const PopoverPopup = ({
  side = "bottom",
  align = "center",
  sideOffset = 8,
  alignOffset,
  arrow = "none",
  anchor,
  collisionPadding,
  container,
  keepMounted,
  className,
  children,
  ...props
}: PopoverPopupProps) => {
  const themeContainer = useThemeContainer();
  const direction = useProvidedTextDirection();

  return (
    <PopoverPrimitive.Portal
      container={container ?? themeContainer ?? undefined}
      keepMounted={keepMounted}
    >
      <PopoverPrimitive.Positioner
        dir={direction}
        side={side}
        align={align}
        sideOffset={sideOffset}
        alignOffset={alignOffset}
        anchor={anchor}
        collisionPadding={collisionPadding}
        className={styles.positioner}
      >
        <PopoverPrimitive.Popup {...props} className={mergeClassNames(styles.popup, className)}>
          {arrow === "shown" && <PopoverPrimitive.Arrow className={styles.arrow} />}
          {children}
        </PopoverPrimitive.Popup>
      </PopoverPrimitive.Positioner>
    </PopoverPrimitive.Portal>
  );
};
