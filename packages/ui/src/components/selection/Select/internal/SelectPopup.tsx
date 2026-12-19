"use client";

import { Select as SelectPrimitive } from "@base-ui/react/select";

import { useProvidedTextDirection } from "../../../layout/DirectionProvider/internal/useProvidedTextDirection";
import { useThemeContainer } from "../../../../theme";
import { mergeClassNames } from "../../../../utilities/styling/mergeClassNames";

import { selectRecipe } from "../Select.classes";
import { type SelectPopupProps } from "../types/SelectPopupProps";

const styles = selectRecipe();

export const SelectPopup = ({
  side = "bottom",
  align = "start",
  sideOffset = 8,
  alignOffset,
  alignItemWithTrigger = false,
  anchor,
  container,
  className,
  ...props
}: SelectPopupProps) => {
  const themeContainer = useThemeContainer();
  const direction = useProvidedTextDirection();

  return (
    <SelectPrimitive.Portal
      container={container === undefined ? (themeContainer ?? undefined) : container}
    >
      <SelectPrimitive.Positioner
        dir={direction}
        side={side}
        align={align}
        sideOffset={sideOffset}
        alignOffset={alignOffset}
        alignItemWithTrigger={alignItemWithTrigger}
        anchor={anchor}
        className={styles.positioner}
      >
        <SelectPrimitive.Popup {...props} className={mergeClassNames(styles.popup, className)} />
      </SelectPrimitive.Positioner>
    </SelectPrimitive.Portal>
  );
};
